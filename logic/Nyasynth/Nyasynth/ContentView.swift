//
//  ContentView.swift
//  Nyasynth
//
//  Created by Michael King on 11/26/26.
//

import AudioToolbox
import SwiftUI

struct ContentView: View {
    let hostModel: AudioUnitHostModel
    @State private var isSheetPresented = false
    @State private var isNoteHeld = false
    
    var margin = 10.0
    var doubleMargin: Double {
        margin * 2.0
    }
    
    var body: some View {
        VStack() {
            VStack {
                if hostModel.audioUnitCrashed {
                    HStack(spacing: 2) {
                        Text("(\(hostModel.viewModel.title))")
                            .textSelection(.enabled)
                        Text("crashed!")
                    }
                    ValidationView(hostModel: hostModel, isSheetPresented: $isSheetPresented)
                } else {
                    VStack {
                        Text("\(hostModel.viewModel.title)")
                            .textSelection(.enabled)
                            .bold()
                        ValidationView(hostModel: hostModel, isSheetPresented: $isSheetPresented)
                        if let viewController = hostModel.viewModel.viewController {
                            AUViewControllerUI(viewController: viewController)
                                .padding(margin)
                        } else {
                            Text(hostModel.viewModel.message)
                                .frame(minWidth: 400, minHeight: 200)
                        }
                    }
                }
            }
            .padding(doubleMargin)
            
            if !hostModel.isEngineRunning {
                ProgressView()
            } else {
                HStack {
                    Text("Hold to Play")
                        .padding()
                        .background(isNoteHeld ? Color.accentColor : Color.gray.opacity(0.3))
                        .cornerRadius(6)
                        .gesture(
                            DragGesture(minimumDistance: 0)
                                .onChanged { _ in
                                    if !isNoteHeld {
                                        isNoteHeld = true
                                        hostModel.noteOn()
                                    }
                                }
                                .onEnded { _ in
                                    isNoteHeld = false
                                    hostModel.noteOff()
                                }
                        )
                    Button("Sinister") {
                        hostModel.playSinister()
                    }
                    .disabled(hostModel.isPlayingSinister)
                }
            }
            Spacer()
                .frame(height: margin)
        }
    }
}

#Preview {
    ContentView(hostModel: AudioUnitHostModel())
}
