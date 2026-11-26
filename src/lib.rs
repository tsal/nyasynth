pub use nyasynth_engine::common;
mod params;
mod ui;
mod ui_knob;

use std::sync::{atomic::Ordering, Arc};

use atomic_float::AtomicF32;
use nih_plug::{nih_export_vst3, prelude::*};

use nyasynth_engine::common::SampleRate;
use nyasynth_engine::engine::{Engine, EngineEvent, EventSource};
use nyasynth_engine::sound_gen::RETRIGGER_TIME;
use params::{meow_parameters, Parameters};

/// The main plugin struct.
pub struct Nyasynth {
    /// The parameters which are shared with the VST host
    params: Arc<Parameters>,
    engine: Engine,
    envelope_amount: Arc<AtomicF32>,
}

impl Plugin for Nyasynth {
    type SysExMessage = ();
    type BackgroundTask = ();

    const NAME: &'static str = "Nyasynth";
    const VENDOR: &'static str = "a2aaron";
    const URL: &'static str = "https://a2aaron.github.io/";
    const EMAIL: &'static str = "aaronko@umich.edu";
    const VERSION: &'static str = "1.0";

    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[AudioIOLayout {
        main_input_channels: None,
        main_output_channels: NonZeroU32::new(2),
        aux_input_ports: &[],
        aux_output_ports: &[],
        names: PortNames::const_default(),
    }];

    const MIDI_INPUT: MidiConfig = MidiConfig::MidiCCs;
    const MIDI_OUTPUT: MidiConfig = MidiConfig::None;

    const SAMPLE_ACCURATE_AUTOMATION: bool = false;
    const HARD_REALTIME_ONLY: bool = false;

    fn initialize(
        &mut self,
        _audio_io_layout: &AudioIOLayout,
        buffer_config: &BufferConfig,
        context: &mut impl InitContext<Self>,
    ) -> bool {
        nih_plug::wrapper::setup_logger();
        nih_log!("Initalizing VST...");
        // On a retrigger, the next note is delayed by RETRIGGER_TIME. Hence, there is a latency
        // of RETRIGGER_TIME. Note that this latency doesn't exist for non-retriggered notes.
        context.set_latency_samples(RETRIGGER_TIME as u32);
        self.engine.set_sample_rate(SampleRate(buffer_config.sample_rate));
        true
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        let sample_rate = SampleRate(context.transport().sample_rate);
        self.engine.set_sample_rate(sample_rate);

        let tempo = context.transport().tempo.unwrap_or(120.0) as f32;

        let params = meow_parameters(&self.params, tempo);

        let (left_out, right_out) = {
            let outputs = buffer.as_slice();
            let (left_out, rest) = outputs.split_first_mut().unwrap();
            let right_out = &mut rest[0];
            (left_out, right_out)
        };

        let max_envelope =
            self.engine
                .render(left_out, right_out, &params, &mut ContextEvents(context));

        self.envelope_amount.store(max_envelope, Ordering::Relaxed);

        ProcessStatus::Normal
    }

    fn filter_state(_state: &mut PluginState) {}

    fn reset(&mut self) {}

    fn deactivate(&mut self) {
        self.engine.all_notes_off();
    }

    fn params(&self) -> Arc<dyn Params> {
        Arc::clone(&self.params) as Arc<dyn Params>
    }

    fn task_executor(&self) -> TaskExecutor<Self> {
        Box::new(|_| ())
    }

    fn editor(&self, _async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        ui::get_editor(self.params.clone(), self.envelope_amount.clone())
    }
}
impl Default for Nyasynth {
    fn default() -> Self {
        Nyasynth {
            params: Arc::new(Parameters::new()),
            engine: Engine::new(),
            envelope_amount: Arc::new(0.0.into()),
        }
    }
}

impl Vst3Plugin for Nyasynth {
    const VST3_CLASS_ID: [u8; 16] = *b"nyasynth.a2aaron";

    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] =
        &[Vst3SubCategory::Synth, Vst3SubCategory::Instrument];
}

impl ClapPlugin for Nyasynth {
    const CLAP_ID: &'static str = "nyasynth";

    const CLAP_DESCRIPTION: Option<&'static str> = Some("The World's Second Meowizer");

    const CLAP_MANUAL_URL: Option<&'static str> = None;

    const CLAP_SUPPORT_URL: Option<&'static str> = Some("https://github.com/a2aaron/nyasynth");

    const CLAP_FEATURES: &'static [ClapFeature] =
        &[ClapFeature::Synthesizer, ClapFeature::Instrument];
}

struct ContextEvents<'a, C>(&'a mut C);

impl<'a, C: ProcessContext<Nyasynth>> EventSource for ContextEvents<'a, C> {
    fn peek_timing(&mut self) -> Option<usize> {
        self.0.peek_event().map(|event| event.timing() as usize)
    }

    fn next(&mut self) -> Option<EngineEvent> {
        match self.0.next_event()? {
            NoteEvent::NoteOn { note, velocity, .. } => Some(EngineEvent::NoteOn { note, velocity }),
            NoteEvent::NoteOff { note, .. } => Some(EngineEvent::NoteOff { note }),
            NoteEvent::MidiPitchBend { value, .. } => Some(EngineEvent::PitchBend(value)),
            _ => None,
        }
    }
}

impl Nyasynth {
    pub fn debug_params(&mut self) -> &mut Arc<Parameters> {
        &mut self.params
    }
}

// Export symbols for main
nih_export_vst3!(Nyasynth);
nih_export_clap!(Nyasynth);
