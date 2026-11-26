//
//  NyasynthExtensionMainView.swift
//  NyasynthExtension
//
//  Created by Michael King on 11/26/26.
//

import SwiftUI

struct NyasynthExtensionMainView: View {
    var parameterTree: ObservableAUParameterGroup
    var envelopeAmount: () -> Float

    @State private var whichCat = 0
    @State private var logoOpen = false

    private let assets = NyasynthAssets.shared

    var body: some View {
        let global: ObservableAUParameterGroup = parameterTree.global
        let layout = assets.layout
        let polycat: ObservableAUParameter = global.polycat

        ZStack(alignment: .topLeading) {
            Color(red: 0x89 / 255.0, green: 0xA9 / 255.0, blue: 0xBD / 255.0)

            Image(nsImage: assets.background)
                .resizable()
                .frame(width: NyasynthScreenSize.width, height: NyasynthScreenSize.height)

            TimelineView(.animation) { _ in
                Image(nsImage: assets.catFrame(set: whichCat, envelope: envelopeAmount()))
                    .interpolation(.none)
                    .resizable()
                    .frame(width: layout.catImage.width, height: layout.catImage.height)
                    .contentShape(Rectangle())
                    .onTapGesture {
                        whichCat = (whichCat + 1) % assets.cats.count
                    }
                    .position(x: layout.catImage.midX, y: layout.catImage.midY)
            }

            knob(global, "meow_attack", layout.meowAttack)
            knob(global, "meow_decay", layout.meowDecay)
            knob(global, "meow_sustain", layout.meowSustain)
            knob(global, "meow_release", layout.meowRelease)
            knob(global, "vibrato_amount", layout.vibratoAmount)
            knob(global, "vibrato_attack", layout.vibratoAttack)
            textSlider(global, "vibrato_rate", layout.vibratoSpeed)
            knob(global, "portamento_time", layout.portamentoTime)
            knob(global, "noise_mix", layout.noiseMix)
            knob(global, "chorus_mix", layout.chorusMix)
            textSlider(global, "pitch_bend", layout.pitchBend)

            Color.clear
                .contentShape(Rectangle())
                .frame(width: layout.polycatButton.width, height: layout.polycatButton.height)
                .onTapGesture {
                    polycat.onEditingChanged(true)
                    polycat.boolValue.toggle()
                    polycat.onEditingChanged(false)
                }
                .position(x: layout.polycatButton.midX, y: layout.polycatButton.midY)

            if polycat.boolValue {
                Image(nsImage: assets.polycatOn)
                    .resizable()
                    .frame(width: layout.polycatOn.width, height: layout.polycatOn.height)
                    .position(x: layout.polycatOn.midX, y: layout.polycatOn.midY)
                    .allowsHitTesting(false)
            }

            Color.clear
                .contentShape(Rectangle())
                .frame(width: layout.nyasynthLogo.width, height: layout.nyasynthLogo.height)
                .onTapGesture {
                    logoOpen.toggle()
                }
                .position(x: layout.nyasynthLogo.midX, y: layout.nyasynthLogo.midY)

            if logoOpen {
                ZStack(alignment: .topLeading) {
                    RoundedRectangle(cornerRadius: 1)
                        .fill(Color.black.opacity(200.0 / 255.0))
                    Text(assets.credits)
                        .font(.custom("DeterminationMono", fixedSize: 11))
                        .foregroundColor(.white)
                        .padding(2)
                }
                .frame(width: layout.catImage.width, height: layout.catImage.height)
                .position(x: layout.catImage.midX, y: layout.catImage.midY)
                .allowsHitTesting(false)
            }
        }
        .frame(width: NyasynthScreenSize.width, height: NyasynthScreenSize.height)
    }

    private func knob(_ group: ObservableAUParameterGroup, _ identifier: String, _ center: CGPoint) -> some View {
        ArcKnob(param: group[dynamicMember: identifier], scale: ParameterScale(identifier: identifier), center: center)
    }

    private func textSlider(_ group: ObservableAUParameterGroup, _ identifier: String, _ location: CGRect) -> some View {
        TextSlider(param: group[dynamicMember: identifier], scale: ParameterScale(identifier: identifier), location: location)
    }
}
