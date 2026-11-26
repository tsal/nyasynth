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
    
    // Playback engine.
    private let engine = AVAudioEngine()
    
    // Whether we are playing.
    private(set) var isPlaying = false
    
    // This block can be used to send MIDI 1.0 byte events to the Audio Unit
    var scheduleMIDIEventBlock: AUScheduleMIDIEventBlock? = nil
    
    // MARK: Initialization
    
    func initComponent(type: String, subType: String, manufacturer: String) async -> ViewController? {
        guard let component = AVAudioUnit.findComponent(type: type, subType: subType, manufacturer: manufacturer) else {
            fatalError("Failed to find component with type: \(type), subtype: \(subType), manufacturer: \(manufacturer))" )
        }
        
        // Instantiate the audio unit.
        do {
            let audioUnit = try await AVAudioUnit.instantiate(
                with: component.audioComponentDescription, options: AudioComponentInstantiationOptions.loadOutOfProcess)
            
            self.avAudioUnit = audioUnit
            
            self.connectAudioUnit(audioUnit)
            
            return await audioUnit.loadAudioUnitViewController()
        } catch {
            return nil
        }
    }
    
    // MARK: Playback State
    
    public func startPlaying() {
        if !isPlaying { startPlayingInternal() }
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

    private func startPlayingInternal() {
        guard self.avAudioUnit != nil else {
            return
        }
        
        let hardwareFormat = engine.outputNode.outputFormat(forBus: 0)
        do {
            try engine.connectNode(engine.mainMixerNode, to: engine.outputNode, format: hardwareFormat)
        } catch {
            fatalError("Could not connect the main mixer to the output. error: \(error).")
        }
        
#if os(iOS) || os(visionOS)
        Task {
            do {
                try await activateSession()
            } catch {
                fatalError("Could not activate the Audio Session. error: \(error).")
            }
            startEngine()
        }
#else
        startEngine()
#endif
    }

#if os(iOS) || os(visionOS)
    @concurrent
    nonisolated private func activateSession() async throws {
        let session = AVAudioSession.sharedInstance()
        try session.setCategory(.playback, mode: .default)
        let activated = try await session.activate(options: [])
        guard activated else {
            fatalError("The Audio Session did not activate.")
        }
    }
#endif

    private func startEngine() {
        do {
            try engine.start()
        } catch {
            isPlaying = false
            fatalError("Could not start engine. error: \(error).")
        }
        
        isPlaying = true
    }
    
    private func connectAudioUnit(_ avAudioUnit: AVAudioUnit) {
        let hardwareFormat = engine.outputNode.outputFormat(forBus: 0)
        
        // Connect the main mixer -> output node
        do {
            try engine.connectNode(engine.mainMixerNode, to: engine.outputNode, format: hardwareFormat)
        } catch {
            fatalError("Could not connect the main mixer to the output. error: \(error).")
        }
        
        // Attach the AVAudioUnit the graph.
        engine.attach(avAudioUnit)
        
        let stereoFormat = AVAudioFormat(standardFormatWithSampleRate: hardwareFormat.sampleRate, channels: 2)
        do {
            try engine.connectNode(avAudioUnit, to: engine.mainMixerNode, format: stereoFormat)
        } catch {
            fatalError("Could not connect the audio unit to the main mixer. error: \(error).")
        }

        scheduleMIDIEventBlock = avAudioUnit.withAUAudioUnit { auAudioUnit in
            auAudioUnit.scheduleMIDIEventBlock
        }
    }
}
