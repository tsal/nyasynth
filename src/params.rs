use std::sync::Arc;

use nih_plug::prelude::{
    BoolParam, Enum, EnumParam, FloatParam, FloatRange, IntParam, IntRange, Param, Params,
};

use nyasynth_engine::common::{Decibel, FilterType, Hertz, Seconds};
use nyasynth_engine::param_consts::*;
use nyasynth_engine::params::{
    ChorusParams, FilterEnvelopeParams, FilterParams, MeowParameters, VibratoEnvelopeParams,
    VibratoLFOParams, VibratoRate, VolumeEnvelopeParams,
};
use nyasynth_engine::sound_gen::NoteShape;

// Default values for master volume
const DEFAULT_MASTER_VOL: Decibel = Decibel::from_db(GAIN_DEFAULT);

// Default values for volume envelope
const DEFAULT_MEOW_ATTACK: Seconds = Seconds::new(MEOW_ATTACK_DEFAULT);
const DEFAULT_MEOW_DECAY: Seconds = Seconds::new(MEOW_DECAY_DEFAULT);
const DEFAULT_MEOW_SUSTAIN: Decibel = Decibel::from_db(MEOW_SUSTAIN_DEFAULT);
const DEFAULT_MEOW_RELEASE: Seconds = Seconds::new(MEOW_RELEASE_DEFAULT);

const DEFAULT_VIBRATO_AMOUNT: f32 = VIBRATO_AMOUNT_DEFAULT;
const DEFAULT_VIBRATO_ATTACK: Seconds = Seconds::new(VIBRATO_ATTACK_DEFAULT);

const DEFAULT_FILTER_ENVLOPE_MOD: Hertz = Hertz(FILTER_ENVELOPE_MOD_DEFAULT);
const DEFAULT_FILTER_DRY_WET: f32 = FILTER_DRY_WET_DEFAULT; // 100% filter
const DEFAULT_FILTER_Q: f32 = FILTER_Q_DEFAULT;
const DEFAULT_FILTER_CUTOFF_FREQ: Hertz = Hertz(FILTER_CUTOFF_FREQ_DEFAULT); // this which will be around 7350 at max meow sustain on max velocity.

const DEFAULT_CHORUS_MIX: f32 = CHORUS_MIX_DEFAULT;
const DEFAULT_CHORUS_DEPTH: f32 = CHORUS_DEPTH_DEFAULT;
const DEFAULT_CHORUS_DISTANCE: f32 = CHORUS_DISTANCE_DEFAULT;
const DEFAULT_CHORUS_RATE: Hertz = Hertz(CHORUS_RATE_DEFAULT);

const DEFAULT_NOISE_MIX: f32 = NOISE_MIX_DEFAULT;

const DEFAULT_PITCHBEND: u8 = PITCH_BEND_DEFAULT as u8; // +12 semis
const DEFAULT_PORTAMENTO: Seconds = Seconds::new(PORTAMENTO_TIME_DEFAULT);
const DEFAULT_POLYCAT: bool = POLYCAT_DEFAULT >= 0.5; // Off

/// Construct a MeowParameters from a normal Parameters. Doing this calls a lot of easing functions
/// so avoid calling it too often (once per block, or ideally only once every time a parameter
/// updates).
pub fn meow_parameters(parameters: &Parameters, tempo: f32) -> MeowParameters {
    fn seconds(param: &FloatParam) -> Seconds {
        Seconds::from(param.value())
    }

    fn hertz(param: &FloatParam) -> Hertz {
        Hertz::from(param.value())
    }

    fn decibel(param: &FloatParam) -> Decibel {
        Decibel::from_db(param.value())
    }

    // This exhaustive destructuring helps ensure that if you add a field to Parameters, that you
    // also need to add a field to MeowParameters.
    let Parameters {
        meow_attack,
        meow_decay,
        meow_sustain,
        meow_release,
        vibrato_amount,
        vibrato_attack,
        vibrato_rate,
        portamento_time,
        noise_mix,
        chorus_mix,
        pitch_bend,
        polycat,
        gain,
        filter_envlope_mod,
        filter_dry_wet,
        filter_q,
        filter_type,
        filter_cutoff_freq,
        chorus_depth,
        chorus_distance,
        chorus_rate,
        vibrato_note_shape,
        chorus_note_shape,
    } = parameters;
    MeowParameters {
        master_vol: decibel(gain),
        noise_mix: noise_mix.value(),
        portamento_time: seconds(portamento_time),
        pitchbend_max: pitch_bend.value() as u8,
        polycat: polycat.value(),
        vol_envelope: VolumeEnvelopeParams {
            attack: seconds(meow_attack),
            decay: seconds(meow_decay),
            sustain: meow_sustain.modulated_normalized_value(),
            release: seconds(meow_release),
        },
        filter: FilterParams {
            cutoff_freq: hertz(filter_cutoff_freq),
            q_value: filter_q.value(),
            filter_type: filter_type.value().into(),
            dry_wet: filter_dry_wet.value(),
        },
        filter_envelope: FilterEnvelopeParams {
            attack: seconds(meow_attack),
            decay: seconds(meow_decay),
            sustain: meow_sustain.modulated_normalized_value(),
            release: seconds(meow_release),
            env_mod: hertz(filter_envlope_mod),
        },
        chorus: ChorusParams {
            rate: Hertz(chorus_rate.value()),
            depth: chorus_depth.value(),
            min_distance: chorus_distance.value(),
            mix: chorus_mix.value(),
        },
        vibrato_attack: VibratoEnvelopeParams {
            attack: Seconds::from(vibrato_attack.value()),
        },
        vibrato_lfo: VibratoLFOParams {
            speed: vibrato_rate.value().as_hz(tempo),
            amount: vibrato_amount.value(),
        },
        vibrato_note_shape: vibrato_note_shape.value(),
        chorus_note_shape: chorus_note_shape.value(),
    }
}

// This deny is triggered if you have a field that isn't read from. The places that you probably need
// to add code are in Parameters::get() and also a corresponding field in MeowParameters.
#[deny(dead_code)]
#[derive(Params)]
pub struct Parameters {
    // Public parameters (exposed in UI)
    #[id = "meow_attack"]
    pub meow_attack: FloatParam,
    #[id = "meow_decay"]
    pub meow_decay: FloatParam,
    #[id = "meow_sustain"]
    pub meow_sustain: FloatParam,
    #[id = "meow_release"]
    pub meow_release: FloatParam,
    #[id = "vibrato_amount"]
    pub vibrato_amount: FloatParam,
    #[id = "vibrato_attack"]
    pub vibrato_attack: FloatParam,
    #[id = "vibrato_rate"]
    pub vibrato_rate: EnumParam<VibratoRate>,
    #[id = "portamento_time"]
    pub portamento_time: FloatParam,
    #[id = "noise_mix"]
    pub noise_mix: FloatParam,
    #[id = "chorus_mix"]
    pub chorus_mix: FloatParam,
    #[id = "pitch_bend"]
    pub pitch_bend: IntParam,
    #[id = "polycat"]
    pub polycat: BoolParam,
    // Internal parameter (not exposed by the original Meowsynth)
    #[id = "gain"]
    gain: FloatParam,
    #[id = "filter_envlope_mod"]
    filter_envlope_mod: FloatParam,
    #[id = "filter_dry_wet"]
    filter_dry_wet: FloatParam,
    #[id = "filter_q"]
    filter_q: FloatParam,
    #[id = "filter_type"]
    filter_type: EnumParam<FilterType>,
    #[id = "filter_cutoff_freq"]
    filter_cutoff_freq: FloatParam,
    #[id = "chorus_depth"]
    chorus_depth: FloatParam,
    #[id = "chorus_distance"]
    chorus_distance: FloatParam,
    #[id = "chorus_rate"]
    chorus_rate: FloatParam,
    // "Debug" parameters (these might become not "debug" pretty soon)
    #[id = "vibrato_note_shape"]
    vibrato_note_shape: EnumParam<NoteShape>,
    #[id = "chorus_note_shape"]
    chorus_note_shape: EnumParam<NoteShape>,
}

impl Default for Parameters {
    fn default() -> Self {
        Parameters::new()
    }
}

impl Parameters {
    pub fn new() -> Parameters {
        fn polycat_formatter(value: bool) -> String {
            if value {
                "On".to_string()
            } else {
                "Off".to_string()
            }
        }

        fn time(name: &'static str, default: Seconds, min: f32, max: f32) -> FloatParam {
            fn formatter(value: f32) -> String {
                if value < 1.0 {
                    format!("{:.1} ms", value * 1000.0)
                } else {
                    format!("{:.2} sec", value)
                }
            }

            let range = FloatRange::Skewed {
                min,
                max,
                factor: FloatRange::skew_factor(-2.0),
            };
            FloatParam::new(name, default.get(), range).with_value_to_string(Arc::new(formatter))
        }

        fn decibel(name: &'static str, default: Decibel, min: f32, max: f32) -> FloatParam {
            fn formatter(decibel: f32) -> String {
                if decibel <= Decibel::NEG_INF_DB_THRESHOLD {
                    "-inf".to_string()
                } else if decibel < 0.0 {
                    format!("{:.2}", decibel)
                } else {
                    format!("+{:.2}", decibel)
                }
            }

            let range = FloatRange::Skewed {
                min,
                max,
                factor: FloatRange::gain_skew_factor(min, max),
            };
            FloatParam::new(name, default.get_db(), range)
                .with_unit(" db")
                .with_value_to_string(Arc::new(formatter))
        }

        fn percent(name: &'static str, default: f32, min: f32, max: f32) -> FloatParam {
            fn formatter(percent: f32) -> String {
                format!("{:.1}", percent * 100.0)
            }
            let range = FloatRange::Linear { min, max };
            FloatParam::new(name, default, range)
                .with_unit(" %")
                .with_value_to_string(Arc::new(formatter))
        }

        pub fn freq(name: &'static str, default: Hertz, range: FloatRange) -> FloatParam {
            fn formatter(hz: f32) -> String {
                if hz < 1000.0 {
                    format!("{:.2} Hz", hz)
                } else {
                    format!("{:.2} kHz", hz / 1000.0)
                }
            }
            FloatParam::new(name, default.get(), range).with_value_to_string(Arc::new(formatter))
        }

        const fn ease_linear(min: f32, max: f32) -> FloatRange {
            FloatRange::Linear { min, max }
        }

        let filter_envelope_mod = Hertz::ease_exp(FILTER_ENVELOPE_MOD_MIN, FILTER_ENVELOPE_MOD_MAX);
        let filter_cutoff_freq = Hertz::ease_exp(FILTER_CUTOFF_FREQ_MIN, FILTER_CUTOFF_FREQ_MAX);
        let filter_q = ease_linear(FILTER_Q_MIN, FILTER_Q_MAX);

        let chorus_rate = Hertz::ease_exp(CHORUS_RATE_MIN, CHORUS_RATE_MAX);
        let chorus_depth = ease_linear(CHORUS_DEPTH_MIN, CHORUS_DEPTH_MAX);
        let chorus_distance = ease_linear(CHORUS_DISTANCE_MIN, CHORUS_DISTANCE_MAX);

        Parameters {
            meow_attack: time("Meow Attack", DEFAULT_MEOW_ATTACK, MEOW_ATTACK_MIN, MEOW_ATTACK_MAX),
            meow_decay: time("Meow Decay", DEFAULT_MEOW_DECAY, MEOW_DECAY_MIN, MEOW_DECAY_MAX),
            meow_sustain: decibel("Meow Sustain", DEFAULT_MEOW_SUSTAIN, MEOW_SUSTAIN_MIN, MEOW_SUSTAIN_MAX),
            meow_release: time("Meow Release", DEFAULT_MEOW_RELEASE, MEOW_RELEASE_MIN, MEOW_RELEASE_MAX),
            vibrato_amount: percent(
                "Vibrato Amount",
                DEFAULT_VIBRATO_AMOUNT,
                VIBRATO_AMOUNT_MIN,
                VIBRATO_AMOUNT_MAX,
            ),
            vibrato_attack: time("Vibrato Attack", DEFAULT_VIBRATO_ATTACK, VIBRATO_ATTACK_MIN, VIBRATO_ATTACK_MAX),
            vibrato_rate: EnumParam::new(
                "Vibrato Rate",
                VibratoRate::from_index(VIBRATO_RATE_DEFAULT as usize),
            ),
            portamento_time: time("Portamento", DEFAULT_PORTAMENTO, PORTAMENTO_TIME_MIN, PORTAMENTO_TIME_MAX),
            noise_mix: percent("Noise", DEFAULT_NOISE_MIX, NOISE_MIX_MIN, NOISE_MIX_MAX),
            chorus_mix: percent("Chorus", DEFAULT_CHORUS_MIX, CHORUS_MIX_MIN, CHORUS_MIX_MAX),
            pitch_bend: IntParam::new(
                "Pitchbend",
                DEFAULT_PITCHBEND as i32,
                IntRange::Linear {
                    min: PITCH_BEND_MIN as i32,
                    max: PITCH_BEND_MAX as i32,
                },
            ),
            polycat: BoolParam::new("Polycat", DEFAULT_POLYCAT)
                .with_value_to_string(Arc::new(polycat_formatter)),
            // Internal parameters (might not be exposed)
            gain: decibel("Master Volume", DEFAULT_MASTER_VOL, GAIN_MIN, GAIN_MAX),
            filter_envlope_mod: freq(
                "Filter EnvMod",
                DEFAULT_FILTER_ENVLOPE_MOD,
                filter_envelope_mod,
            ),
            filter_dry_wet: percent(
                "Filter DryWet",
                DEFAULT_FILTER_DRY_WET,
                FILTER_DRY_WET_MIN,
                FILTER_DRY_WET_MAX,
            ),
            filter_q: FloatParam::new("Filter Q", DEFAULT_FILTER_Q, filter_q),
            filter_type: EnumParam::new(
                "Filter Type",
                FilterType::from_index(FILTER_TYPE_DEFAULT as usize),
            ),
            filter_cutoff_freq: freq(
                "Filter Cutoff",
                DEFAULT_FILTER_CUTOFF_FREQ,
                filter_cutoff_freq,
            ),
            chorus_depth: FloatParam::new("Chorus Depth", DEFAULT_CHORUS_DEPTH, chorus_depth),
            chorus_distance: FloatParam::new(
                "Chorus Distance",
                DEFAULT_CHORUS_DISTANCE,
                chorus_distance,
            ),
            chorus_rate: freq("Chorus Rate", DEFAULT_CHORUS_RATE, chorus_rate),
            vibrato_note_shape: EnumParam::new(
                "Vibrato Note Shape",
                NoteShape::from_index(VIBRATO_NOTE_SHAPE_DEFAULT as usize),
            ),
            chorus_note_shape: EnumParam::new(
                "Chorus Note Shape",
                NoteShape::from_index(CHORUS_NOTE_SHAPE_DEFAULT as usize),
            ),
        }
    }
}

