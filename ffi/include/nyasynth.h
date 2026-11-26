#include <stdarg.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdlib.h>
#include <AudioToolbox/AudioToolbox.h>

#define NYASYNTH_LATENCY_SAMPLES (uint32_t)RETRIGGER_TIME

/**
 * The threshold for which Decibel values below it will be treated as negative
 * infinity dB.
 */
#define Decibel_NEG_INF_DB_THRESHOLD -70.0

#define MAX_CHORUS_DEPTH CHORUS_DEPTH_MAX

#define MAX_CHORUS_DISTANCE CHORUS_DISTANCE_MAX

#define MEOW_ATTACK_MIN 0.001

#define MEOW_ATTACK_MAX 10.0

#define MEOW_ATTACK_DEFAULT 0.03

#define MEOW_DECAY_MIN 0.001

#define MEOW_DECAY_MAX 5.0

#define MEOW_DECAY_DEFAULT 1.25

#define MEOW_SUSTAIN_MIN -24.0

#define MEOW_SUSTAIN_MAX 0.0

#define MEOW_SUSTAIN_DEFAULT -15.0

#define MEOW_RELEASE_MIN 0.001

#define MEOW_RELEASE_MAX 4.0

#define MEOW_RELEASE_DEFAULT 0.49

#define VIBRATO_AMOUNT_MIN 0.0

#define VIBRATO_AMOUNT_MAX 1.0

#define VIBRATO_AMOUNT_DEFAULT 0.0

#define VIBRATO_ATTACK_MIN 0.001

#define VIBRATO_ATTACK_MAX 5.0

#define VIBRATO_ATTACK_DEFAULT 0.0

#define VIBRATO_RATE_MIN 0.0

#define VIBRATO_RATE_MAX 7.0

#define VIBRATO_RATE_DEFAULT 5.0

#define PORTAMENTO_TIME_MIN 0.0001

#define PORTAMENTO_TIME_MAX 5.0

#define PORTAMENTO_TIME_DEFAULT 0.12

#define NOISE_MIX_MIN 0.0

#define NOISE_MIX_MAX 1.0

#define NOISE_MIX_DEFAULT 0.0

#define CHORUS_MIX_MIN 0.0

#define CHORUS_MIX_MAX 1.0

#define CHORUS_MIX_DEFAULT 0.0

#define PITCH_BEND_MIN 1.0

#define PITCH_BEND_MAX 12.0

#define PITCH_BEND_DEFAULT 12.0

#define POLYCAT_MIN 0.0

#define POLYCAT_MAX 1.0

#define POLYCAT_DEFAULT 0.0

#define GAIN_MIN -36.0

#define GAIN_MAX 12.0

#define GAIN_DEFAULT -6.0

#define FILTER_ENVELOPE_MOD_MIN 0.0

#define FILTER_ENVELOPE_MOD_MAX 22100.0

#define FILTER_ENVELOPE_MOD_DEFAULT 7000.0

#define FILTER_DRY_WET_MIN 0.0

#define FILTER_DRY_WET_MAX 1.0

#define FILTER_DRY_WET_DEFAULT 1.0

#define FILTER_Q_MIN 0.01

#define FILTER_Q_MAX 10.0

#define FILTER_Q_DEFAULT 2.5

#define FILTER_TYPE_MIN 0.0

#define FILTER_TYPE_MAX 4.0

#define FILTER_TYPE_DEFAULT 1.0

#define FILTER_CUTOFF_FREQ_MIN 20.0

#define FILTER_CUTOFF_FREQ_MAX 22100.0

#define FILTER_CUTOFF_FREQ_DEFAULT 350.0

#define CHORUS_DEPTH_MIN 0.0

#define CHORUS_DEPTH_MAX 100.0

#define CHORUS_DEPTH_DEFAULT 44.0

#define CHORUS_DISTANCE_MIN 0.0

#define CHORUS_DISTANCE_MAX 1000.0

#define CHORUS_DISTANCE_DEFAULT 450.0

#define CHORUS_RATE_MIN 0.1

#define CHORUS_RATE_MAX 10.0

#define CHORUS_RATE_DEFAULT 0.33

#define VIBRATO_NOTE_SHAPE_MIN 0.0

#define VIBRATO_NOTE_SHAPE_MAX 2.0

#define VIBRATO_NOTE_SHAPE_DEFAULT 2.0

#define CHORUS_NOTE_SHAPE_MIN 0.0

#define CHORUS_NOTE_SHAPE_MAX 2.0

#define CHORUS_NOTE_SHAPE_DEFAULT 0.0

#define PARAM_COUNT 23

enum ParamId
#if defined(__cplusplus) || __STDC_VERSION__ >= 202311L
  : uint32_t
#endif // defined(__cplusplus) || __STDC_VERSION__ >= 202311L
 {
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
};
#ifndef __cplusplus
#if __STDC_VERSION__ >= 202311L
typedef enum ParamId ParamId;
#else
typedef uint32_t ParamId;
#endif // __STDC_VERSION__ >= 202311L
#endif // __cplusplus

typedef struct NyasynthEngine NyasynthEngine;

typedef uintptr_t SampleTime;



#define RETRIGGER_TIME 88

#ifdef __cplusplus
extern "C" {
#endif // __cplusplus

struct NyasynthEngine *nyasynth_create(float sample_rate);

void nyasynth_destroy(struct NyasynthEngine *engine);

void nyasynth_set_sample_rate(struct NyasynthEngine *engine, float sample_rate);

void nyasynth_set_param(struct NyasynthEngine *engine, uint32_t id, float value);

float nyasynth_get_param(const struct NyasynthEngine *engine, uint32_t id);

float nyasynth_get_envelope(const struct NyasynthEngine *engine);

void nyasynth_all_notes_off(struct NyasynthEngine *engine);

void nyasynth_render(struct NyasynthEngine *engine,
                     float *left,
                     float *right,
                     uint32_t num_frames,
                     const AURenderEvent *events,
                     int64_t buffer_start_time,
                     float tempo);

#ifdef __cplusplus
}  // extern "C"
#endif  // __cplusplus
