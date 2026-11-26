#[cfg(not(nyasynth_au))]
use nih_plug::prelude::Enum;

use crate::common::{Decibel, Hertz, Seconds};
use crate::param_consts::{CHORUS_DEPTH_MAX, CHORUS_DISTANCE_MAX};
use crate::sound_gen::NoteShape;

pub const MAX_CHORUS_DEPTH: f32 = CHORUS_DEPTH_MAX;
pub const MAX_CHORUS_DISTANCE: f32 = CHORUS_DISTANCE_MAX;

/// The public facing parameters struct containing the computed values for each parameter value.
/// Avoid constructing too many of these--it is expensive to do so.
pub struct MeowParameters {
    pub master_vol: Decibel,
    pub noise_mix: f32,
    pub portamento_time: Seconds,
    pub pitchbend_max: u8,
    pub polycat: bool,
    pub vol_envelope: VolumeEnvelopeParams,
    pub filter: FilterParams,
    pub filter_envelope: FilterEnvelopeParams,
    pub chorus: ChorusParams,
    pub vibrato_attack: VibratoEnvelopeParams,
    pub vibrato_lfo: VibratoLFOParams,
    pub vibrato_note_shape: NoteShape,
    pub chorus_note_shape: NoteShape,
}

pub struct ChorusParams {
    pub rate: Hertz,
    pub depth: f32,
    pub min_distance: f32,
    pub mix: f32,
}

// A set of immutable envelope parameters. The envelope is defined as follows:
// - In the attack phase, the envelope value goes from the `zero` value to the
//   `max` value.
// - In the decay phase, the envelope value goes from the `max` value to the
//   `sustain` value.
// - In the sustain phase, the envelope value is constant at the `sustain` value.
// - In the release phase, the envelope value goes from the `sustain` value to
//   `zero` value.
// The envelope value is then scaled by the `multiply` value
pub trait EnvelopeParams<T> {
    // In seconds, how long attack phase is
    fn attack(&self) -> Seconds;
    // In seconds, how long hold phase is
    fn hold(&self) -> Seconds;
    // In seconds, how long decay phase is
    fn decay(&self) -> Seconds;
    // The value to go to during sustain phase
    fn sustain(&self) -> T;
    // In seconds, how long release phase is
    fn release(&self) -> Seconds;
    // In -1.0 to 1.0 range usually. Multiplied by the value given by the ADSR
    fn multiply(&self) -> f32 {
        1.0
    }
}

pub struct VolumeEnvelopeParams {
    pub attack: Seconds,
    pub decay: Seconds,
    pub sustain: f32,
    pub release: Seconds,
}

impl EnvelopeParams<f32> for VolumeEnvelopeParams {
    fn attack(&self) -> Seconds {
        self.attack
    }

    fn hold(&self) -> Seconds {
        Seconds::ZERO
    }

    fn decay(&self) -> Seconds {
        self.decay
    }

    fn sustain(&self) -> f32 {
        self.sustain
    }

    fn release(&self) -> Seconds {
        self.release
    }
}

pub struct FilterEnvelopeParams {
    pub attack: Seconds,
    pub sustain: f32,
    pub decay: Seconds,
    pub release: Seconds,
    pub env_mod: Hertz,
}

impl EnvelopeParams<f32> for FilterEnvelopeParams {
    fn attack(&self) -> Seconds {
        self.attack
    }

    fn hold(&self) -> Seconds {
        Seconds::ZERO
    }

    fn decay(&self) -> Seconds {
        self.decay
    }

    fn sustain(&self) -> f32 {
        self.sustain
    }

    fn release(&self) -> Seconds {
        self.release
    }
}

pub struct FilterParams {
    pub cutoff_freq: Hertz,
    pub q_value: f32,
    pub filter_type: biquad::Type<f32>,
    pub dry_wet: f32,
}

#[derive(Debug)]
pub struct VibratoLFOParams {
    pub speed: Hertz,
    pub amount: f32,
}

pub struct VibratoEnvelopeParams {
    pub attack: Seconds,
}

impl EnvelopeParams<f32> for VibratoEnvelopeParams {
    fn attack(&self) -> Seconds {
        self.attack
    }

    fn hold(&self) -> Seconds {
        Seconds::ZERO
    }

    fn decay(&self) -> Seconds {
        Seconds::new(0.001)
    }

    fn sustain(&self) -> f32 {
        1.0
    }

    fn release(&self) -> Seconds {
        Seconds::new(5.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(not(nyasynth_au), derive(Enum))]
pub enum VibratoRate {
    #[cfg_attr(not(nyasynth_au), name = "4 bar")]
    FourBar,
    #[cfg_attr(not(nyasynth_au), name = "2 bar")]
    TwoBar,
    #[cfg_attr(not(nyasynth_au), name = "1 bar")]
    OneBar,
    #[cfg_attr(not(nyasynth_au), name = "1/2")]
    Half,
    #[cfg_attr(not(nyasynth_au), name = "1/4")]
    Quarter,
    #[cfg_attr(not(nyasynth_au), name = "1/8")]
    Eighth,
    #[cfg_attr(not(nyasynth_au), name = "1/12")]
    Twelfth,
    #[cfg_attr(not(nyasynth_au), name = "1/16")]
    Sixteenth,
}

impl VibratoRate {
    /// Converts the vibrato rate to herts, given a tempo in beats per minute
    pub fn as_hz(&self, tempo: f32) -> Hertz {
        let beats_per_seconds = tempo / 60.0;
        let multiplier = match self {
            VibratoRate::FourBar => 1.0 / 16.0,
            VibratoRate::TwoBar => 1.0 / 8.0,
            VibratoRate::OneBar => 1.0 / 4.0,
            VibratoRate::Half => 1.0 / 2.0,
            VibratoRate::Quarter => 1.0,
            VibratoRate::Eighth => 2.0,
            VibratoRate::Twelfth => 3.0,
            VibratoRate::Sixteenth => 4.0,
        };
        let hertz = beats_per_seconds * multiplier;
        Hertz::new(hertz)
    }
}
