use std::sync::atomic::{AtomicU32, Ordering};

use crate::param_consts::*;
#[cfg(nyasynth_au)]
use crate::{
    common::{Decibel, FilterType, Hertz, Seconds},
    params::{
        ChorusParams, FilterEnvelopeParams, FilterParams, MeowParameters, VibratoEnvelopeParams,
        VibratoLFOParams, VibratoRate, VolumeEnvelopeParams,
    },
    sound_gen::NoteShape,
};

pub const PARAM_COUNT: usize = 23;

#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParamId {
    MeowAttack = 0,
    MeowDecay = 1,
    MeowSustain = 2,
    MeowRelease = 3,
    VibratoAmount = 4,
    VibratoAttack = 5,
    VibratoRate = 6,
    PortamentoTime = 7,
    NoiseMix = 8,
    ChorusMix = 9,
    PitchBend = 10,
    Polycat = 11,
    Gain = 12,
    FilterEnvelopeMod = 13,
    FilterDryWet = 14,
    FilterQ = 15,
    FilterType = 16,
    FilterCutoffFreq = 17,
    ChorusDepth = 18,
    ChorusDistance = 19,
    ChorusRate = 20,
    VibratoNoteShape = 21,
    ChorusNoteShape = 22,
}

impl ParamId {
    pub fn from_u32(value: u32) -> Option<ParamId> {
        let id = match value {
            0 => ParamId::MeowAttack,
            1 => ParamId::MeowDecay,
            2 => ParamId::MeowSustain,
            3 => ParamId::MeowRelease,
            4 => ParamId::VibratoAmount,
            5 => ParamId::VibratoAttack,
            6 => ParamId::VibratoRate,
            7 => ParamId::PortamentoTime,
            8 => ParamId::NoiseMix,
            9 => ParamId::ChorusMix,
            10 => ParamId::PitchBend,
            11 => ParamId::Polycat,
            12 => ParamId::Gain,
            13 => ParamId::FilterEnvelopeMod,
            14 => ParamId::FilterDryWet,
            15 => ParamId::FilterQ,
            16 => ParamId::FilterType,
            17 => ParamId::FilterCutoffFreq,
            18 => ParamId::ChorusDepth,
            19 => ParamId::ChorusDistance,
            20 => ParamId::ChorusRate,
            21 => ParamId::VibratoNoteShape,
            22 => ParamId::ChorusNoteShape,
            _ => return None,
        };
        Some(id)
    }

    pub fn range(self) -> (f32, f32, f32) {
        match self {
            ParamId::MeowAttack => (MEOW_ATTACK_MIN, MEOW_ATTACK_MAX, MEOW_ATTACK_DEFAULT),
            ParamId::MeowDecay => (MEOW_DECAY_MIN, MEOW_DECAY_MAX, MEOW_DECAY_DEFAULT),
            ParamId::MeowSustain => (MEOW_SUSTAIN_MIN, MEOW_SUSTAIN_MAX, MEOW_SUSTAIN_DEFAULT),
            ParamId::MeowRelease => (MEOW_RELEASE_MIN, MEOW_RELEASE_MAX, MEOW_RELEASE_DEFAULT),
            ParamId::VibratoAmount => (
                VIBRATO_AMOUNT_MIN,
                VIBRATO_AMOUNT_MAX,
                VIBRATO_AMOUNT_DEFAULT,
            ),
            ParamId::VibratoAttack => (
                VIBRATO_ATTACK_MIN,
                VIBRATO_ATTACK_MAX,
                VIBRATO_ATTACK_DEFAULT,
            ),
            ParamId::VibratoRate => (VIBRATO_RATE_MIN, VIBRATO_RATE_MAX, VIBRATO_RATE_DEFAULT),
            ParamId::PortamentoTime => (
                PORTAMENTO_TIME_MIN,
                PORTAMENTO_TIME_MAX,
                PORTAMENTO_TIME_DEFAULT,
            ),
            ParamId::NoiseMix => (NOISE_MIX_MIN, NOISE_MIX_MAX, NOISE_MIX_DEFAULT),
            ParamId::ChorusMix => (CHORUS_MIX_MIN, CHORUS_MIX_MAX, CHORUS_MIX_DEFAULT),
            ParamId::PitchBend => (PITCH_BEND_MIN, PITCH_BEND_MAX, PITCH_BEND_DEFAULT),
            ParamId::Polycat => (POLYCAT_MIN, POLYCAT_MAX, POLYCAT_DEFAULT),
            ParamId::Gain => (GAIN_MIN, GAIN_MAX, GAIN_DEFAULT),
            ParamId::FilterEnvelopeMod => (
                FILTER_ENVELOPE_MOD_MIN,
                FILTER_ENVELOPE_MOD_MAX,
                FILTER_ENVELOPE_MOD_DEFAULT,
            ),
            ParamId::FilterDryWet => (
                FILTER_DRY_WET_MIN,
                FILTER_DRY_WET_MAX,
                FILTER_DRY_WET_DEFAULT,
            ),
            ParamId::FilterQ => (FILTER_Q_MIN, FILTER_Q_MAX, FILTER_Q_DEFAULT),
            ParamId::FilterType => (FILTER_TYPE_MIN, FILTER_TYPE_MAX, FILTER_TYPE_DEFAULT),
            ParamId::FilterCutoffFreq => (
                FILTER_CUTOFF_FREQ_MIN,
                FILTER_CUTOFF_FREQ_MAX,
                FILTER_CUTOFF_FREQ_DEFAULT,
            ),
            ParamId::ChorusDepth => (CHORUS_DEPTH_MIN, CHORUS_DEPTH_MAX, CHORUS_DEPTH_DEFAULT),
            ParamId::ChorusDistance => (
                CHORUS_DISTANCE_MIN,
                CHORUS_DISTANCE_MAX,
                CHORUS_DISTANCE_DEFAULT,
            ),
            ParamId::ChorusRate => (CHORUS_RATE_MIN, CHORUS_RATE_MAX, CHORUS_RATE_DEFAULT),
            ParamId::VibratoNoteShape => (
                VIBRATO_NOTE_SHAPE_MIN,
                VIBRATO_NOTE_SHAPE_MAX,
                VIBRATO_NOTE_SHAPE_DEFAULT,
            ),
            ParamId::ChorusNoteShape => (
                CHORUS_NOTE_SHAPE_MIN,
                CHORUS_NOTE_SHAPE_MAX,
                CHORUS_NOTE_SHAPE_DEFAULT,
            ),
        }
    }
}

pub struct ParamValues {
    values: [AtomicU32; PARAM_COUNT],
}

impl ParamValues {
    pub fn new() -> ParamValues {
        let values = std::array::from_fn(|index| {
            let id = ParamId::from_u32(index as u32).unwrap();
            AtomicU32::new(id.range().2.to_bits())
        });
        ParamValues { values }
    }

    pub fn get(&self, id: ParamId) -> f32 {
        f32::from_bits(self.values[id as usize].load(Ordering::Relaxed))
    }
}

#[cfg(nyasynth_au)]
impl ParamValues {
    pub fn set(&self, id: ParamId, value: f32) {
        let (min, max, _) = id.range();
        self.values[id as usize].store(value.clamp(min, max).to_bits(), Ordering::Relaxed);
    }

    pub fn to_meow_parameters(&self, tempo: f32) -> MeowParameters {
        let seconds = |id: ParamId| Seconds::from(self.get(id));
        let hertz = |id: ParamId| Hertz::from(self.get(id));
        let index = |id: ParamId| self.get(id).round() as usize;
        let sustain = sustain_normalized(self.get(ParamId::MeowSustain));

        MeowParameters {
            master_vol: Decibel::from_db(self.get(ParamId::Gain)),
            noise_mix: self.get(ParamId::NoiseMix),
            portamento_time: seconds(ParamId::PortamentoTime),
            pitchbend_max: self.get(ParamId::PitchBend).round() as u8,
            polycat: self.get(ParamId::Polycat) >= 0.5,
            vol_envelope: VolumeEnvelopeParams {
                attack: seconds(ParamId::MeowAttack),
                decay: seconds(ParamId::MeowDecay),
                sustain,
                release: seconds(ParamId::MeowRelease),
            },
            filter: FilterParams {
                cutoff_freq: hertz(ParamId::FilterCutoffFreq),
                q_value: self.get(ParamId::FilterQ),
                filter_type: filter_type(index(ParamId::FilterType)).into(),
                dry_wet: self.get(ParamId::FilterDryWet),
            },
            filter_envelope: FilterEnvelopeParams {
                attack: seconds(ParamId::MeowAttack),
                decay: seconds(ParamId::MeowDecay),
                sustain,
                release: seconds(ParamId::MeowRelease),
                env_mod: hertz(ParamId::FilterEnvelopeMod),
            },
            chorus: ChorusParams {
                rate: Hertz(self.get(ParamId::ChorusRate)),
                depth: self.get(ParamId::ChorusDepth),
                min_distance: self.get(ParamId::ChorusDistance),
                mix: self.get(ParamId::ChorusMix),
            },
            vibrato_attack: VibratoEnvelopeParams {
                attack: seconds(ParamId::VibratoAttack),
            },
            vibrato_lfo: VibratoLFOParams {
                speed: vibrato_rate(index(ParamId::VibratoRate)).as_hz(tempo),
                amount: self.get(ParamId::VibratoAmount),
            },
            vibrato_note_shape: note_shape(index(ParamId::VibratoNoteShape)),
            chorus_note_shape: note_shape(index(ParamId::ChorusNoteShape)),
        }
    }
}

#[cfg(nyasynth_au)]
fn db_to_gain(db: f32) -> f32 {
    if db > -100.0 {
        10.0f32.powf(db * 0.05)
    } else {
        0.0
    }
}

#[cfg(nyasynth_au)]
fn sustain_normalized(db: f32) -> f32 {
    let min = MEOW_SUSTAIN_MIN;
    let max = MEOW_SUSTAIN_MAX;
    let min_gain = db_to_gain(min);
    let max_gain = db_to_gain(max);
    let middle_gain = db_to_gain((max + min) / 2.0);
    let factor = 0.5f32.log((middle_gain - min_gain) / (max_gain - min_gain));
    ((db.clamp(min, max) - min) / (max - min)).powf(factor)
}

#[cfg(nyasynth_au)]
fn filter_type(index: usize) -> FilterType {
    match index {
        0 => FilterType::SinglePoleLowPass,
        1 => FilterType::LowPass,
        2 => FilterType::HighPass,
        3 => FilterType::BandPass,
        _ => FilterType::Notch,
    }
}

#[cfg(nyasynth_au)]
fn vibrato_rate(index: usize) -> VibratoRate {
    match index {
        0 => VibratoRate::FourBar,
        1 => VibratoRate::TwoBar,
        2 => VibratoRate::OneBar,
        3 => VibratoRate::Half,
        4 => VibratoRate::Quarter,
        5 => VibratoRate::Eighth,
        6 => VibratoRate::Twelfth,
        _ => VibratoRate::Sixteenth,
    }
}

#[cfg(nyasynth_au)]
fn note_shape(index: usize) -> NoteShape {
    match index {
        0 => NoteShape::Sine,
        1 => NoteShape::Sawtooth,
        _ => NoteShape::Triangle,
    }
}
