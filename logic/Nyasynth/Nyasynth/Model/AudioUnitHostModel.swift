//
//  AudioUnitHostModel.swift
//  Nyasynth
//
//  Created by Michael King on 11/26/26.
//

import SwiftUI
import CoreMIDI
import AudioToolbox
import AVFAudio

@MainActor
@Observable
class AudioUnitHostModel {
    /// The playback engine used to play audio.
    private let playEngine = SimplePlayEngine()

    /// The model providing information about the current Audio Unit
    var viewModel = AudioUnitViewModel()

    var isPlaying: Bool { playEngine.isPlaying }
    
    var audioUnitCrashed = false

    private(set) var isPlayingSinister = false

    /// Audio Component Description
    let type: String
    let subType: String
    let manufacturer: String

    let wantsMIDI: Bool
    let isFreeRunning: Bool

    let auValString: String
    
    private let instanceInvalidationNotifcation = Notification.Name(String(kAudioComponentInstanceInvalidationNotification))

    var validationResult: AudioComponentValidationResult?
    var currentValidationData: String?
    
    init(type: String = "aumu", subType: String = "Nyas", manufacturer: String = "A2ar") {
        self.type = type
        self.subType = subType
        self.manufacturer = manufacturer

        let wantsMIDI = type.fourCharCode == kAudioUnitType_MIDIProcessor ||
        type.fourCharCode == kAudioUnitType_MusicDevice ||
        type.fourCharCode == kAudioUnitType_MusicEffect
        self.wantsMIDI = wantsMIDI

        let isFreeRunning = type.fourCharCode == kAudioUnitType_MIDIProcessor ||
        type.fourCharCode == kAudioUnitType_MusicDevice ||
        type.fourCharCode == kAudioUnitType_Generator
        self.isFreeRunning = isFreeRunning

        auValString = "\(type) \(subType) \(manufacturer)"

        setupNotifications()
        loadAudioUnit()
    }

    private func loadAudioUnit() {
        Task {
            let viewController = await playEngine.initComponent(type: type, subType: subType, manufacturer: manufacturer)

            if let audioUnit = playEngine.avAudioUnit {
                Task { @MainActor in
                    let (validationResult, validationData) = await validateAU(audioUnit: audioUnit)
                    self.validationResult = validationResult
                    self.currentValidationData = validationData
                }
            }
                self.viewModel = AudioUnitViewModel(showMIDIContols: self.wantsMIDI,
                                                    title: self.auValString,
                                                    message: "Successfully loaded (\(self.auValString))",
                                                    viewController: viewController)
                
                if self.isFreeRunning {
                    self.playEngine.startPlaying()
            }
        }
    }
    
    private func setupNotifications() {
        let notificationName = Notification.Name(instanceInvalidationNotifcation.rawValue)
        NotificationCenter.default.addObserver(forName: notificationName, object: nil, queue: nil) { [weak self] notification in
            guard let self = self else { return }
            if let _ = notification.object as? AUAudioUnit {
                Task { @MainActor in
                    self.audioUnitCrashed = true
                }
            }
        }
    }
    
    private func validateAU(audioUnit: AVAudioUnit) async -> (AudioComponentValidationResult, String) {
        await withCheckedContinuation { continuation in
            let validationParameters: [String: Any] = ["ForceValidation": true]
            let component = audioUnit.withAUAudioUnit { auAudioUnit in
                auAudioUnit.component
            }

            AudioComponentValidateWithResults(component, validationParameters as CFDictionary) { @Sendable result, output in
                let formattedOutput: String

                if let validationDict = output as? [String: Any],
                   let rawOutput = validationDict["Output"] as? [String] {
                    formattedOutput = rawOutput.joined(separator: "\n")
                } else {
                    formattedOutput = "Validation probably crashed"
                }

                print(formattedOutput)
                
                continuation.resume(returning: (result, formattedOutput))
            }
        }
    }
    
    deinit {
        NotificationCenter.default.removeObserver(self, name: instanceInvalidationNotifcation, object: nil)
    }

    func noteOn() {
        if !playEngine.isPlaying {
            playEngine.startPlaying()
        }
        playEngine.noteOn()
    }

    func noteOff() {
        playEngine.noteOff()
    }

    func playSinister() {
        guard !isPlayingSinister else {
            return
        }
        isPlayingSinister = true
        if !playEngine.isPlaying {
            playEngine.startPlaying()
        }
        let previousPolycat = playEngine.setPolycat(true)
        Task {
            await playEngine.playSinister()
            _ = playEngine.setPolycat(previousPolycat)
            isPlayingSinister = false
        }
    }
}
