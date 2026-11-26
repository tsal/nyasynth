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
        GeometryReader { geometry in
            let scale = min(
                1,
                geometry.size.width / NyasynthScreenSize.width,
                geometry.size.height / NyasynthScreenSize.height
            )
            panel
                .scaleEffect(scale)
                .frame(width: geometry.size.width, height: geometry.size.height)
        }
        .frame(
            minWidth: 0, idealWidth: NyasynthScreenSize.width, maxWidth: .infinity,
            minHeight: 0, idealHeight: NyasynthScreenSize.height, maxHeight: .infinity
        )
    }

    @ViewBuilder
    private var panel: some View {
        let layout = assets.layout
        let polycat = parameterTree.parameter(Polycat)

        ZStack(alignment: .topLeading) {
            Color(red: 0x89 / 255.0, green: 0xA9 / 255.0, blue: 0xBD / 255.0)

            Image(platformImage: assets.background)
                .resizable()
                .frame(width: NyasynthScreenSize.width, height: NyasynthScreenSize.height)

            TimelineView(.animation) { _ in
                Image(platformImage: assets.catFrame(set: whichCat, envelope: envelopeAmount()))
                    .interpolation(.none)
                    .resizable()
                    .frame(width: layout.catImage.width, height: layout.catImage.height)
                    .contentShape(Rectangle())
                    .onTapGesture {
                        whichCat = (whichCat + 1) % assets.cats.count
                    }
                    .position(x: layout.catImage.midX, y: layout.catImage.midY)
            }

            knob(MeowAttack, layout.meowAttack)
            knob(MeowDecay, layout.meowDecay)
            knob(MeowSustain, layout.meowSustain)
            knob(MeowRelease, layout.meowRelease)
            knob(VibratoAmount, layout.vibratoAmount)
            knob(VibratoAttack, layout.vibratoAttack)
            textSlider(VibratoRate, layout.vibratoSpeed)
            knob(PortamentoTime, layout.portamentoTime)
            knob(NoiseMix, layout.noiseMix)
            knob(ChorusMix, layout.chorusMix)
            textSlider(PitchBend, layout.pitchBend)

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
                Image(platformImage: assets.polycatOn)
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

    private func knob(_ id: ParamId, _ center: CGPoint) -> some View {
        ArcKnob(param: parameterTree.parameter(id), scale: ParameterScale(id), center: center)
    }

    private func textSlider(_ id: ParamId, _ location: CGRect) -> some View {
        TextSlider(param: parameterTree.parameter(id), scale: ParameterScale(id), location: location)
    }
}
