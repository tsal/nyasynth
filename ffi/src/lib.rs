#![cfg(nyasynth_au)]

use std::slice;
use std::sync::atomic::{AtomicU32, Ordering};

use nyasynth_engine::common::SampleRate;
use nyasynth_engine::engine::{Engine, EngineEvent, EventSource};
use nyasynth_engine::param_values::{ParamId, ParamValues};
use nyasynth_engine::sound_gen::RETRIGGER_TIME;

pub const NYASYNTH_LATENCY_SAMPLES: u32 = RETRIGGER_TIME as u32;

pub struct NyasynthEngine {
    engine: Engine,
    params: ParamValues,
    envelope: AtomicU32,
}

const AU_RENDER_EVENT_PARAMETER: u8 = 1;
const AU_RENDER_EVENT_PARAMETER_RAMP: u8 = 2;
const AU_RENDER_EVENT_MIDI: u8 = 8;

#[repr(C, packed(4))]
#[derive(Clone, Copy)]
pub struct AURenderEventHeader {
    pub next: *const AURenderEvent,
    pub event_sample_time: i64,
    pub event_type: u8,
    pub reserved: u8,
}

#[repr(C, packed(4))]
#[derive(Clone, Copy)]
pub struct AUParameterEvent {
    pub next: *const AURenderEvent,
    pub event_sample_time: i64,
    pub event_type: u8,
    pub reserved: [u8; 3],
    pub ramp_duration_sample_frames: u32,
    pub parameter_address: u64,
    pub value: f32,
}

#[repr(C, packed(4))]
#[derive(Clone, Copy)]
pub struct AUMIDIEvent {
    pub next: *const AURenderEvent,
    pub event_sample_time: i64,
    pub event_type: u8,
    pub reserved: u8,
    pub length: u16,
    pub cable: u8,
    pub data: [u8; 3],
}

#[repr(C)]
pub union AURenderEvent {
    pub head: AURenderEventHeader,
    pub parameter: AUParameterEvent,
    pub midi: AUMIDIEvent,
}

struct RenderEvents {
    current: *const AURenderEvent,
    buffer_start_time: i64,
}

impl EventSource for RenderEvents {
    fn peek_timing(&mut self) -> Option<usize> {
        if self.current.is_null() {
            return None;
        }
        let head = unsafe { (*self.current).head };
        Some((head.event_sample_time - self.buffer_start_time).max(0) as usize)
    }

    fn next(&mut self) -> Option<EngineEvent> {
        if self.current.is_null() {
            return None;
        }
        let event = self.current;
        let head = unsafe { (*event).head };
        self.current = head.next;
        if head.event_type != AU_RENDER_EVENT_MIDI {
            return None;
        }
        let midi = unsafe { (*event).midi };
        decode_midi(midi.length, midi.data)
    }
}

fn decode_midi(length: u16, data: [u8; 3]) -> Option<EngineEvent> {
    if length < 3 {
        return None;
    }
    match data[0] & 0xF0 {
        0x90 if data[2] == 0 => Some(EngineEvent::NoteOff { note: data[1] }),
        0x90 => Some(EngineEvent::NoteOn {
            note: data[1],
            velocity: data[2] as f32 / 127.0,
        }),
        0x80 => Some(EngineEvent::NoteOff { note: data[1] }),
        0xE0 => Some(EngineEvent::PitchBend(
            (data[1] as u16 + ((data[2] as u16) << 7)) as f32 / ((1 << 14) - 1) as f32,
        )),
        _ => None,
    }
}

#[no_mangle]
pub extern "C" fn nyasynth_create(sample_rate: f32) -> *mut NyasynthEngine {
    let mut engine = Engine::new();
    if let Some(sample_rate) = SampleRate::new(sample_rate) {
        engine.set_sample_rate(sample_rate);
    }
    Box::into_raw(Box::new(NyasynthEngine {
        engine,
        params: ParamValues::new(),
        envelope: AtomicU32::new(0.0f32.to_bits()),
    }))
}

#[no_mangle]
pub unsafe extern "C" fn nyasynth_destroy(engine: *mut NyasynthEngine) {
    if !engine.is_null() {
        drop(Box::from_raw(engine));
    }
}

#[no_mangle]
pub unsafe extern "C" fn nyasynth_set_sample_rate(engine: *mut NyasynthEngine, sample_rate: f32) {
    let Some(engine) = engine.as_mut() else {
        return;
    };
    if let Some(sample_rate) = SampleRate::new(sample_rate) {
        engine.engine.set_sample_rate(sample_rate);
    }
}

#[no_mangle]
pub unsafe extern "C" fn nyasynth_set_param(engine: *mut NyasynthEngine, id: u32, value: f32) {
    if engine.is_null() {
        return;
    }
    if let Some(id) = ParamId::from_u32(id) {
        (*engine).params.set(id, value);
    }
}

#[no_mangle]
pub unsafe extern "C" fn nyasynth_get_param(engine: *const NyasynthEngine, id: u32) -> f32 {
    if engine.is_null() {
        return 0.0;
    }
    match ParamId::from_u32(id) {
        Some(id) => (*engine).params.get(id),
        None => 0.0,
    }
}

#[no_mangle]
pub unsafe extern "C" fn nyasynth_get_envelope(engine: *const NyasynthEngine) -> f32 {
    if engine.is_null() {
        return 0.0;
    }
    f32::from_bits((*engine).envelope.load(Ordering::Relaxed))
}

#[no_mangle]
pub unsafe extern "C" fn nyasynth_all_notes_off(engine: *mut NyasynthEngine) {
    if let Some(engine) = engine.as_mut() {
        engine.engine.all_notes_off();
    }
}

#[no_mangle]
pub unsafe extern "C" fn nyasynth_render(
    engine: *mut NyasynthEngine,
    left: *mut f32,
    right: *mut f32,
    num_frames: u32,
    events: *const AURenderEvent,
    buffer_start_time: i64,
    tempo: f32,
) {
    if engine.is_null() || left.is_null() || right.is_null() || num_frames == 0 {
        return;
    }
    let renderer = &mut (*engine).engine;
    let values = &(*engine).params;
    let left = slice::from_raw_parts_mut(left, num_frames as usize);
    let right = slice::from_raw_parts_mut(right, num_frames as usize);

    let mut current = events;
    while !current.is_null() {
        let head = (*current).head;
        if head.event_type == AU_RENDER_EVENT_PARAMETER
            || head.event_type == AU_RENDER_EVENT_PARAMETER_RAMP
        {
            let parameter = (*current).parameter;
            if let Some(id) = u32::try_from(parameter.parameter_address)
                .ok()
                .and_then(ParamId::from_u32)
            {
                values.set(id, parameter.value);
            }
        }
        current = head.next;
    }

    let params = values.to_meow_parameters(tempo);
    let mut events = RenderEvents {
        current: events,
        buffer_start_time,
    };
    let envelope = renderer.render(left, right, &params, &mut events);
    (*engine).envelope.store(envelope.to_bits(), Ordering::Relaxed);
}
