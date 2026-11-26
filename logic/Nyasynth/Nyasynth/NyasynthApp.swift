//
//  NyasynthApp.swift
//  Nyasynth
//
//  Created by Michael King on 11/26/26.
//

import SwiftUI

@main
struct NyasynthApp: App {
    private let hostModel = AudioUnitHostModel()

    var body: some Scene {
        WindowGroup {
            ContentView(hostModel: hostModel)
        }
    }
}
