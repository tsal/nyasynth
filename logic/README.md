# Nyasynth AU

This is an Audio Unit (AUv3) version of Nyasynth for Logic Pro. It is a clone of the VST3 plugin: it runs the same Rust engine, publishes the same parameters, and reproduces the same interface.

## Building

1. Install Xcode 27 or later. The project uses the `project.xcproj` format, which older versions of Xcode cannot open.
2. Install the Rust targets for macOS, and for iPhone and iPad devices and the simulator:

   ```sh
   rustup target add aarch64-apple-darwin x86_64-apple-darwin
   rustup target add aarch64-apple-ios aarch64-apple-ios-sim
   ```

3. Create `Nyasynth/Signing.local.xcconfig` with your Apple developer team ID. This file is git-ignored.

   ```
   DEVELOPMENT_TEAM = YOUR_TEAM_ID
   ```

4. Open `Nyasynth/Nyasynth.xcodeproj` and build the `Nyasynth` scheme. The build compiles the Rust library automatically.
5. Run the Nyasynth app once. This registers the Audio Unit so Logic Pro can find it under Nyasynth.

## Knob curves

The knobs map their position to a value differently from the VST3 plugin. Here, time and frequency knobs use a logarithmic curve and the rest use a straight line. The VST3 plugin uses nih_plug's skewed ranges instead. The same knob position can therefore produce a slightly different value in each plugin, but a given value sounds the same in both.
