//
//  Parameters.swift
//  NyasynthExtension
//
//  Created by Michael King on 11/26/26.
//

import Foundation
import AudioToolbox

private let readWriteLogarithmic: AudioUnitParameterOptions = [.flag_IsWritable, .flag_IsReadable, .flag_DisplayLogarithmic]

private let vibratoRateNames = ["4 bar", "2 bar", "1 bar", "1/2", "1/4", "1/8", "1/12", "1/16"]
private let filterTypeNames = ["Low Pass (Single Pole)", "Low Pass", "High Pass", "Band Pass", "Notch"]
private let noteShapeNames = ["Sine", "Sawtooth", "Triangle"]

let NyasynthExtensionParameterSpecs = validated(ParameterTreeSpec {
    ParameterGroupSpec(identifier: "global", name: "Global") {
        ParameterSpec(
            address: MeowAttack,
            identifier: "meow_attack",
            name: "Meow Attack",
            units: .seconds,
            valueRange: Float(MEOW_ATTACK_MIN)...Float(MEOW_ATTACK_MAX),
            defaultValue: Float(MEOW_ATTACK_DEFAULT),
            flags: readWriteLogarithmic
        )
        ParameterSpec(
            address: MeowDecay,
            identifier: "meow_decay",
            name: "Meow Decay",
            units: .seconds,
            valueRange: Float(MEOW_DECAY_MIN)...Float(MEOW_DECAY_MAX),
            defaultValue: Float(MEOW_DECAY_DEFAULT),
            flags: readWriteLogarithmic
        )
        ParameterSpec(
            address: MeowSustain,
            identifier: "meow_sustain",
            name: "Meow Sustain",
            units: .decibels,
            valueRange: Float(MEOW_SUSTAIN_MIN)...Float(MEOW_SUSTAIN_MAX),
            defaultValue: Float(MEOW_SUSTAIN_DEFAULT)
        )
        ParameterSpec(
            address: MeowRelease,
            identifier: "meow_release",
            name: "Meow Release",
            units: .seconds,
            valueRange: Float(MEOW_RELEASE_MIN)...Float(MEOW_RELEASE_MAX),
            defaultValue: Float(MEOW_RELEASE_DEFAULT),
            flags: readWriteLogarithmic
        )
        ParameterSpec(
            address: VibratoAmount,
            identifier: "vibrato_amount",
            name: "Vibrato Amount",
            units: .generic,
            valueRange: Float(VIBRATO_AMOUNT_MIN)...Float(VIBRATO_AMOUNT_MAX),
            defaultValue: Float(VIBRATO_AMOUNT_DEFAULT)
        )
        ParameterSpec(
            address: VibratoAttack,
            identifier: "vibrato_attack",
            name: "Vibrato Attack",
            units: .seconds,
            valueRange: Float(VIBRATO_ATTACK_MIN)...Float(VIBRATO_ATTACK_MAX),
            defaultValue: Float(VIBRATO_ATTACK_DEFAULT),
            flags: readWriteLogarithmic
        )
        ParameterSpec(
            address: VibratoRate,
            identifier: "vibrato_rate",
            name: "Vibrato Rate",
            units: .indexed,
            valueRange: Float(VIBRATO_RATE_MIN)...Float(VIBRATO_RATE_MAX),
            defaultValue: Float(VIBRATO_RATE_DEFAULT),
            valueStrings: vibratoRateNames
        )
        ParameterSpec(
            address: PortamentoTime,
            identifier: "portamento_time",
            name: "Portamento",
            units: .seconds,
            valueRange: Float(PORTAMENTO_TIME_MIN)...Float(PORTAMENTO_TIME_MAX),
            defaultValue: Float(PORTAMENTO_TIME_DEFAULT),
            flags: readWriteLogarithmic
        )
        ParameterSpec(
            address: NoiseMix,
            identifier: "noise_mix",
            name: "Noise",
            units: .generic,
            valueRange: Float(NOISE_MIX_MIN)...Float(NOISE_MIX_MAX),
            defaultValue: Float(NOISE_MIX_DEFAULT)
        )
        ParameterSpec(
            address: ChorusMix,
            identifier: "chorus_mix",
            name: "Chorus",
            units: .generic,
            valueRange: Float(CHORUS_MIX_MIN)...Float(CHORUS_MIX_MAX),
            defaultValue: Float(CHORUS_MIX_DEFAULT)
        )
        ParameterSpec(
            address: PitchBend,
            identifier: "pitch_bend",
            name: "Pitchbend",
            units: .generic,
            valueRange: Float(PITCH_BEND_MIN)...Float(PITCH_BEND_MAX),
            defaultValue: Float(PITCH_BEND_DEFAULT)
        )
        ParameterSpec(
            address: Polycat,
            identifier: "polycat",
            name: "Polycat",
            units: .boolean,
            valueRange: Float(POLYCAT_MIN)...Float(POLYCAT_MAX),
            defaultValue: Float(POLYCAT_DEFAULT)
        )
        ParameterSpec(
            address: Gain,
            identifier: "gain",
            name: "Master Volume",
            units: .decibels,
            valueRange: Float(GAIN_MIN)...Float(GAIN_MAX),
            defaultValue: Float(GAIN_DEFAULT)
        )
        ParameterSpec(
            address: FilterEnvelopeMod,
            identifier: "filter_envlope_mod",
            name: "Filter EnvMod",
            units: .hertz,
            valueRange: Float(FILTER_ENVELOPE_MOD_MIN)...Float(FILTER_ENVELOPE_MOD_MAX),
            defaultValue: Float(FILTER_ENVELOPE_MOD_DEFAULT)
        )
        ParameterSpec(
            address: FilterDryWet,
            identifier: "filter_dry_wet",
            name: "Filter DryWet",
            units: .generic,
            valueRange: Float(FILTER_DRY_WET_MIN)...Float(FILTER_DRY_WET_MAX),
            defaultValue: Float(FILTER_DRY_WET_DEFAULT)
        )
        ParameterSpec(
            address: FilterQ,
            identifier: "filter_q",
            name: "Filter Q",
            units: .generic,
            valueRange: Float(FILTER_Q_MIN)...Float(FILTER_Q_MAX),
            defaultValue: Float(FILTER_Q_DEFAULT)
        )
        ParameterSpec(
            address: FilterType,
            identifier: "filter_type",
            name: "Filter Type",
            units: .indexed,
            valueRange: Float(FILTER_TYPE_MIN)...Float(FILTER_TYPE_MAX),
            defaultValue: Float(FILTER_TYPE_DEFAULT),
            valueStrings: filterTypeNames
        )
        ParameterSpec(
            address: FilterCutoffFreq,
            identifier: "filter_cutoff_freq",
            name: "Filter Cutoff",
            units: .hertz,
            valueRange: Float(FILTER_CUTOFF_FREQ_MIN)...Float(FILTER_CUTOFF_FREQ_MAX),
            defaultValue: Float(FILTER_CUTOFF_FREQ_DEFAULT),
            flags: readWriteLogarithmic
        )
        ParameterSpec(
            address: ChorusDepth,
            identifier: "chorus_depth",
            name: "Chorus Depth",
            units: .generic,
            valueRange: Float(CHORUS_DEPTH_MIN)...Float(CHORUS_DEPTH_MAX),
            defaultValue: Float(CHORUS_DEPTH_DEFAULT)
        )
        ParameterSpec(
            address: ChorusDistance,
            identifier: "chorus_distance",
            name: "Chorus Distance",
            units: .generic,
            valueRange: Float(CHORUS_DISTANCE_MIN)...Float(CHORUS_DISTANCE_MAX),
            defaultValue: Float(CHORUS_DISTANCE_DEFAULT)
        )
        ParameterSpec(
            address: ChorusRate,
            identifier: "chorus_rate",
            name: "Chorus Rate",
            units: .hertz,
            valueRange: Float(CHORUS_RATE_MIN)...Float(CHORUS_RATE_MAX),
            defaultValue: Float(CHORUS_RATE_DEFAULT),
            flags: readWriteLogarithmic
        )
        ParameterSpec(
            address: VibratoNoteShape,
            identifier: "vibrato_note_shape",
            name: "Vibrato Note Shape",
            units: .indexed,
            valueRange: Float(VIBRATO_NOTE_SHAPE_MIN)...Float(VIBRATO_NOTE_SHAPE_MAX),
            defaultValue: Float(VIBRATO_NOTE_SHAPE_DEFAULT),
            valueStrings: noteShapeNames
        )
        ParameterSpec(
            address: ChorusNoteShape,
            identifier: "chorus_note_shape",
            name: "Chorus Note Shape",
            units: .indexed,
            valueRange: Float(CHORUS_NOTE_SHAPE_MIN)...Float(CHORUS_NOTE_SHAPE_MAX),
            defaultValue: Float(CHORUS_NOTE_SHAPE_DEFAULT),
            valueStrings: noteShapeNames
        )
    }
})

extension ParameterTreeSpec {
    var allParameterSpecs: [ParameterSpec] {
        children
            .compactMap { $0 as? ParameterGroupSpec }
            .flatMap { $0.children }
            .compactMap { $0 as? ParameterSpec }
    }

    func spec(_ id: ParamId) -> ParameterSpec {
        guard let spec = allParameterSpecs.first(where: { $0.address == AUParameterAddress(id.rawValue) }) else {
            fatalError("No parameter spec for ParamId \(id.rawValue)")
        }
        return spec
    }
}

private func validated(_ tree: ParameterTreeSpec) -> ParameterTreeSpec {
    let addresses = Set(tree.allParameterSpecs.map(\.address))
    for rawValue in 0..<UInt32(PARAM_COUNT) {
        precondition(addresses.contains(AUParameterAddress(rawValue)), "Parameters.swift has no spec for ParamId \(rawValue)")
    }
    return tree
}

extension ParameterSpec {
    init(
        address: ParamId,
        identifier: String,
        name: String,
        units: AudioUnitParameterUnit,
        valueRange: ClosedRange<AUValue>,
        defaultValue: AUValue,
        unitName: String? = nil,
        flags: AudioUnitParameterOptions = [AudioUnitParameterOptions.flag_IsWritable, AudioUnitParameterOptions.flag_IsReadable],
        valueStrings: [String]? = nil,
        dependentParameters: [NSNumber]? = nil
    ) {
        self.init(address: AUParameterAddress(address.rawValue),
                  identifier: identifier,
                  name: name,
                  units: units,
                  valueRange: valueRange,
                  defaultValue: defaultValue,
                  unitName: unitName,
                  flags: flags,
                  valueStrings: valueStrings,
                  dependentParameters: dependentParameters)
    }
}
