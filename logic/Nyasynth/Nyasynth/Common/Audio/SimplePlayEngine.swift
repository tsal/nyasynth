//
//  SimplePlayEngine.swift
//  Nyasynth
//
//  Created by Michael King on 11/26/26.
//

import Foundation
import CoreAudioKit
import AVFoundation
@preconcurrency import AVFAudio

#if os(iOS) || os(visionOS)
import UIKit
#elseif os(macOS)
import AppKit
#endif

/// Wraps and Audio Unit extension and provides helper functions.
extension AVAudioUnit {

    static fileprivate func findComponent(type: String, subType: String, manufacturer: String) -> AVAudioUnitComponent? {
        // Make a component description matching any Audio Unit of the selected component type.
        let description = AudioComponentDescription(componentType: type.fourCharCode!,
                                                    componentSubType: subType.fourCharCode!,
                                                    componentManufacturer: manufacturer.fourCharCode!,
                                                    componentFlags: 0,
                                                    componentFlagsMask: 0)
        return AVAudioUnitComponentManager.shared().components(matching: description).first
    }
  
    @MainActor
    fileprivate func loadAudioUnitViewController() async -> ViewController? {
        // 1. Bridge the completion-handler API inside the synchronous closure
        let viewController: ViewController? = await withCheckedContinuation { continuation in
            withAUAudioUnit { auAudioUnit in
                auAudioUnit.requestViewController { vc in
                    continuation.resume(returning: vc)
                }
            }
        }
        
        // 2. Assign to AUGenericViewController while already on @MainActor
        if #available(macOS 13.0, iOS 16.0, *), viewController == nil {
            let genericViewController = AUGenericViewController()
            withAUAudioUnit { auAudioUnit in
                genericViewController.auAudioUnit = copy auAudioUnit
            }
            return genericViewController
        }
        
        return viewController
    }
}

/// Manages the interaction with the AudioToolbox and AVFoundation frameworks.
@MainActor
@Observable
public class SimplePlayEngine {
    
    var avAudioUnit: AVAudioUnit?
    
    // Synchronizes starting/stopping the engine.
    private let stateChangeQueue = DispatchQueue(label: "com.example.apple-samplecode.StateChangeQueue")
    
    // Playback engine.
    private let engine = AVAudioEngine()
    
    // Whether we are playing.
    private(set) var isPlaying = false
    
    // This block will be called every render cycle and will receive MIDI events
    private let midiOutBlock: AUMIDIOutputEventBlock = { sampleTime, cable, length, data in return noErr }
    
    // This block can be used to send MIDI 1.0 byte events to the Audio Unit
    var scheduleMIDIEventBlock: AUScheduleMIDIEventBlock? = nil
    
    // MARK: Initialization
    
    func initComponent(type: String, subType: String, manufacturer: String) async -> ViewController? {
        // Reset the engine to remove any configured audio units.
        reset()
        
        guard let component = AVAudioUnit.findComponent(type: type, subType: subType, manufacturer: manufacturer) else {
            fatalError("Failed to find component with type: \(type), subtype: \(subType), manufacturer: \(manufacturer))" )
        }
        
        // Instantiate the audio unit.
        do {
            let audioUnit = try await AVAudioUnit.instantiate(
                with: component.audioComponentDescription, options: AudioComponentInstantiationOptions.loadOutOfProcess)
            
            self.avAudioUnit = audioUnit
            
            self.connect(avAudioUnit: audioUnit)
            
            return await audioUnit.loadAudioUnitViewController()
        } catch {
            return nil
        }
    }
    
    private func setSessionActive(_ active: Bool) {
#if os(iOS) || os(visionOS)
        do {
            let session = AVAudioSession.sharedInstance()
            try session.setCategory(.playback, mode: .default)
            try session.setActive(active)
        } catch {
            fatalError("Could not set Audio Session active \(active). error: \(error).")
        }
#endif
    }
    
    // MARK: Playback State
    
    public func startPlaying() {
        stateChangeQueue.sync {
            if !self.isPlaying { self.startPlayingInternal() }
        }
    }
    
    public func stopPlaying() {
        stateChangeQueue.sync {
            if self.isPlaying { self.stopPlayingInternal() }
        }
    }
    
    public func noteOn(_ note: UInt8 = 72) {
        sendMIDI([0x90, note, 100])
    }

    public func noteOff(_ note: UInt8 = 72) {
        sendMIDI([0x80, note, 0])
    }

    func setPolycat(_ enabled: Bool) -> Bool {
        guard let avAudioUnit else {
            return false
        }
        return avAudioUnit.withAUAudioUnit { auAudioUnit in
            guard let polycat = auAudioUnit.parameterTree?.allParameters.first(where: { $0.identifier == "polycat" }) else {
                return false
            }
            let previous = polycat.value >= 0.5
            polycat.value = enabled ? 1 : 0
            return previous
        }
    }

    func playSinister() async {
        let melody: [(note: UInt8, hold: Int, rest: Int)] = [
            (81, 120, 0), (79, 120, 0), (81, 240, 500),
            (79, 120, 0), (77, 120, 0), (76, 120, 0), (74, 120, 0), (73, 120, 0), (74, 600, 200),
        ]
        for step in melody {
            noteOn(step.note)
            try? await Task.sleep(for: .milliseconds(step.hold))
            noteOff(step.note)
            if step.rest > 0 {
                try? await Task.sleep(for: .milliseconds(step.rest))
            }
        }

        let chord: [UInt8] = [50, 53, 57]
        for note in chord {
            noteOn(note)
            try? await Task.sleep(for: .milliseconds(400))
        }
        try? await Task.sleep(for: .milliseconds(2500))
        for note in chord {
            noteOff(note)
        }
    }

    private func sendMIDI(_ bytes: [UInt8]) {
        guard let scheduleMIDIEventBlock else {
            return
        }
        bytes.withUnsafeBufferPointer { buffer in
            scheduleMIDIEventBlock(AUEventSampleTimeImmediate, 0, buffer.count, buffer.baseAddress!)
        }
    }

    public func togglePlay() -> Bool {
        if isPlaying {
            stopPlaying()
        } else {
            startPlaying()
        }
        return isPlaying
    }
    
    private func startPlayingInternal() {
        guard self.avAudioUnit != nil else {
            return
        }
        
        // assumptions: we are protected by stateChangeQueue. we are not playing.
        setSessionActive(true)
        
        let hardwareFormat = engine.outputNode.outputFormat(forBus: 0)
        do {
            try engine.connectNode(engine.mainMixerNode, to: engine.outputNode, format: hardwareFormat)
        } catch {
            fatalError("Could not connect the main mixer to the output. error: \(error).")
        }
        
        // Start the engine.
        do {
            try engine.start()
        } catch {
            isPlaying = false
            fatalError("Could not start engine. error: \(error).")
        }
        
        isPlaying = true
    }
    
    private func stopPlayingInternal() {
        guard self.avAudioUnit != nil else {
            return
        }
        
        engine.stop()
        isPlaying = false
        setSessionActive(false)
    }
    
    public func reset() {
        connect(avAudioUnit: nil)
    }
    
    public func connect(avAudioUnit: AVAudioUnit?, completion: @escaping (() -> Void) = {}) {
        guard let avAudioUnit = self.avAudioUnit else {
            return
        }
        
        // Break the audio unit -> mixer connection
        engine.disconnectNodeInput(engine.mainMixerNode)
        
        // We're done with the unit; release all references.
        engine.detach(avAudioUnit)
        
        // Internal function to resume playing and call the completion handler.
        func rewiringComplete() {
            scheduleMIDIEventBlock = avAudioUnit.withAUAudioUnit { auAudioUnit in
                auAudioUnit.scheduleMIDIEventBlock
            }
            completion()
        }
        
        let hardwareFormat = engine.outputNode.outputFormat(forBus: 0)
        
        // Connect the main mixer -> output node
        do {
            try engine.connectNode(engine.mainMixerNode, to: engine.outputNode, format: hardwareFormat)
        } catch {
            fatalError("Could not connect the main mixer to the output. error: \(error).")
        }
        
        avAudioUnit.withAUAudioUnit { auAudioUnit in
            if !auAudioUnit.midiOutputNames.isEmpty {
                auAudioUnit.midiOutputEventBlock = midiOutBlock
            }
        }
        
        // Attach the AVAudioUnit the graph.
        engine.attach(avAudioUnit)
        
        let stereoFormat = AVAudioFormat(standardFormatWithSampleRate: hardwareFormat.sampleRate, channels: 2)
        do {
            try engine.connectNode(avAudioUnit, to: engine.mainMixerNode, format: stereoFormat)
        } catch {
            fatalError("Could not connect the audio unit to the main mixer. error: \(error).")
        }
        rewiringComplete()
    }
}
