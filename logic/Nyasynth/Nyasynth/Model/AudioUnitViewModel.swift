//
//  AudioUnitViewModel.swift
//  Nyasynth
//
//  Created by Michael King on 11/26/26.
//

import SwiftUI
import AudioToolbox
import CoreAudioKit

struct AudioUnitViewModel {
    var title: String = "-"
    var message: String = "No Audio Unit loaded.."
    var viewController: ViewController?
}
