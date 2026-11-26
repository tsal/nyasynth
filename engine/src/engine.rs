#[cfg(not(nyasynth_au))]
use nih_plug::prelude::{Smoother, SmoothingStyle};

use crate::chorus::Chorus;
use crate::common::{lerp, Note, Pitch, Pitchbend, SampleRate, Vel};
#[cfg(nyasynth_au)]
use crate::compat_smoother::CompatSmoother;
use crate::keys::KeyTracker;
use crate::params::MeowParameters;
use crate::sound_gen::{NoiseGenerator, Oscillator, Voice};

pub enum EngineEvent {
    NoteOn { note: u8, velocity: f32 },
    NoteOff { note: u8 },
    PitchBend(f32),
}

pub trait EventSource {
    fn peek_timing(&mut self) -> Option<usize>;
    fn next(&mut self) -> Option<EngineEvent>;
}

pub struct Engine {
    /// All the notes to be played.
    notes: Vec<Voice>,
    #[cfg(not(nyasynth_au))]
    pitch_bend_smoother: Smoother<Pitchbend>,
    #[cfg(nyasynth_au)]
    pitch_bend_smoother: CompatSmoother,
    key_tracker: KeyTracker,
    // The vibrato LFO is global--the vibrato amount is shared across all generators, although each
    // generator gets it's own vibrato envelope.
    vibrato_lfo: Oscillator,
    // The chorus effect is also global.
    chorus: Chorus,
    /// The global noise generator
    noise_generator: NoiseGenerator,
    sample_rate: SampleRate,
}

impl Engine {
    pub fn new() -> Engine {
        let sample_rate = SampleRate::from(44100.0);
        Engine {
            notes: Vec::with_capacity(16),
            key_tracker: KeyTracker::new(),
            vibrato_lfo: Oscillator::new(),
            chorus: Chorus::new(sample_rate),
            noise_generator: NoiseGenerator::new(),
            sample_rate: SampleRate(44100.0),
            #[cfg(not(nyasynth_au))]
            pitch_bend_smoother: Smoother::new(SmoothingStyle::Linear(0.1)),
            #[cfg(nyasynth_au)]
            pitch_bend_smoother: CompatSmoother::new(),
        }
    }

    pub fn set_sample_rate(&mut self, sample_rate: SampleRate) {
        if sample_rate != self.sample_rate {
            self.sample_rate = sample_rate;
            self.chorus.set_sample_rate(sample_rate);
        }
    }

    pub fn render(
        &mut self,
        left_out: &mut [f32],
        right_out: &mut [f32],
        params: &MeowParameters,
        events: &mut impl EventSource,
    ) -> f32 {
        let sample_rate = self.sample_rate;
        let num_samples = left_out.len();

        // remove "dead" notes
        // we do this _before_ processing any events
        // because this is the start of a new frame, and we want to make sure
        // that midi messages do not apply to dead notes
        // ex: if we do this after processing midi messages, a bug occurs where
        // - frame 0 - note is in release state and is dead by end of frame
        // - frame 1 - process events send midi messages to dead note
        // - frame 1 - process removes dead note
        // - frame 1 - user is confused to why note does not play despite holding
        //             down key (the KeyOn event was "eaten" by the dead note!)
        {
            // this weird block is required because the closure in `retain` captures all of `self`
            // if you pass it `self.sample_rate` or `self.params`. Doing it like this allows it to
            // only capture the `params` field, which avoids the issue of cannot borrow while
            // mutably borrowed
            self.notes.retain(|gen| gen.is_alive(sample_rate, &params));
        }

        let mut block_start = 0;
        let mut max_envelope = 0.0f32;
        while block_start < num_samples {
            // Initially set the block size to 64 (or, if the number of samples in the buffer
            // is smaller than 64, to just that value)
            let mut block_len = (num_samples - block_start).min(64);
            // Consume all events from the context which happen before or at the start
            // of the block. This also shrinks the current block if there would be an event within
            // the block.
            while let Some(timing) = events.peek_timing() {
                // If the event occurs before or at the start of this block, then process the event
                if timing <= block_start {
                    if let Some(event) = events.next() {
                        self.process_event(&params, sample_rate, event)
                    }
                } else if timing < block_start + block_len {
                    // If the event would occur in the middle of the block, then do not process the
                    // event and cut this block short such that the event occurs on the first
                    // sample of the next block.
                    block_len = timing - block_start;
                } else {
                    break;
                }
            }

            let block_end = block_start + block_len;

            // Fill each block with zeros
            left_out[block_start..block_end].fill(0.0);
            right_out[block_start..block_end].fill(0.0);

            let vibrato_params = &params.vibrato_lfo;

            for i in 0..block_len {
                // Get the vibrato modifier, which is global across all of the voices. (Note that each
                // generator gets it's own vibrato envelope).
                let vibrato_mod = self.vibrato_lfo.next_sample(
                    sample_rate,
                    params.vibrato_note_shape,
                    vibrato_params.speed,
                ) * vibrato_params.amount;

                let pitch_bend = self.pitch_bend_smoother.next();

                for voice in &mut self.notes {
                    let (left, right, total_volume) = voice.next_sample(
                        &params,
                        &mut self.noise_generator,
                        sample_rate,
                        pitch_bend,
                        vibrato_mod,
                    );
                    max_envelope = max_envelope.max(total_volume);

                    left_out[block_start + i] += left;
                    right_out[block_start + i] += right;
                }
            }

            block_start = block_end;
        }

        let chorus_params = &params.chorus;
        // Chorus  and other post processing effects
        for i in 0..num_samples {
            let left = left_out[i];
            let right = right_out[i];

            // Get the chorus effect
            let chorus = self.chorus.next_sample(
                left,
                sample_rate,
                &chorus_params,
                params.chorus_note_shape,
            );

            let left = lerp(left, chorus, chorus_params.mix);
            let right = lerp(right, chorus, chorus_params.mix);

            left_out[i] = left * params.master_vol.get_amp();
            right_out[i] = right * params.master_vol.get_amp();
        }

        max_envelope
    }

    pub fn all_notes_off(&mut self) {
        // Turn all notes off (this is done so that notes do not "dangle", since
        // its possible that noteoff won't ever be recieved).
        for note in &mut self.notes {
            note.note_off();
        }
    }

    fn process_event(
        &mut self,
        params: &MeowParameters,
        sample_rate: SampleRate,
        event: EngineEvent,
    ) {
        match event {
            EngineEvent::NoteOn { note, velocity } => {
                let vel = Vel::new(velocity);
                let note = Note(note);
                let polycat = params.polycat;
                let bend_note = self.key_tracker.note_on(note, vel, polycat);
                if polycat {
                    // In polycat mode, we simply add the new note.
                    let start_pitch = bend_note.map(Pitch::from_note);
                    let gen = Voice::new(&params, start_pitch, note, vel, sample_rate);
                    self.notes.push(gen);
                } else {
                    // Monocat mode.

                    // If there are no generators playing, start a new note
                    if self.notes.len() == 0 {
                        let gen = Voice::new(&params, None, note, vel, sample_rate);
                        self.notes.push(gen);
                    } else {
                        // If there is a generator playing, retrigger it. If the generator is release state
                        // then also do portamento.
                        let last_note = self.notes.last_mut().unwrap();
                        let bend_from_current = !last_note.is_released();
                        let new_gen = last_note.start_crossfade(
                            params,
                            sample_rate,
                            params.portamento_time,
                            bend_from_current,
                            note,
                            vel,
                        );
                        self.notes.push(new_gen);
                    }
                };
            }
            EngineEvent::NoteOff { note } => {
                let polycat = params.polycat;
                let note = Note(note);
                let top_of_stack = self.key_tracker.note_off(note);

                if polycat {
                    // On note off, send note off to all sound generators matching the note
                    // This is done only to notes which are not yet released
                    for gen in self
                        .notes
                        .iter_mut()
                        .filter(|gen| !gen.is_released() && gen.note == note)
                    {
                        gen.note_off();
                    }
                } else {
                    // Monocat mode.

                    if self.key_tracker.held_keys.len() == 0 {
                        // If there aren't any notes currently being held anymore, just send note off
                        self.notes.iter_mut().for_each(|x| x.note_off());
                    } else {
                        // If there is a sound playing and the key tracker has a new top-of-stack note,
                        // then ask the generator retrigger.
                        match (self.notes.last_mut(), top_of_stack) {
                            (None, None) => (),
                            (None, Some(_)) => (),
                            (Some(_), None) => (),
                            (Some(gen), Some((new_note, new_vel))) => {
                                let new_gen = gen.start_crossfade(
                                    params,
                                    sample_rate,
                                    params.portamento_time,
                                    true,
                                    new_note,
                                    new_vel,
                                );
                                self.notes.push(new_gen)
                            }
                        }
                    }
                }
            }
            EngineEvent::PitchBend(value) => {
                let pitch_bend = Pitchbend::from_zero_one_range(value);
                self.pitch_bend_smoother
                    .set_target(sample_rate.get(), pitch_bend);
            }
        }
    }
}
