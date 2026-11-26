import SwiftUI
import AudioToolbox

struct ParameterScale {
    let min: Float
    let max: Float
    let logarithmic: Bool
    let valueStrings: [String]?

    init(identifier: String) {
        let spec = NyasynthExtensionParameterSpecs.children
            .compactMap { $0 as? ParameterGroupSpec }
            .flatMap { $0.children }
            .compactMap { $0 as? ParameterSpec }
            .first { $0.identifier == identifier }!
        min = spec.minValue
        max = spec.maxValue
        logarithmic = spec.flags.contains(.flag_DisplayLogarithmic)
        valueStrings = spec.valueStrings
    }

    func normalized(_ value: Float) -> Float {
        let clamped = Swift.min(Swift.max(value, min), max)
        if logarithmic {
            return (log(clamped) - log(min)) / (log(max) - log(min))
        }
        return (clamped - min) / (max - min)
    }

    func value(_ normalized: Float) -> Float {
        if logarithmic {
            return exp(log(min) + normalized * (log(max) - log(min)))
        }
        return min + normalized * (max - min)
    }

    func text(_ value: Float) -> String {
        let index = Int(value.rounded())
        if let valueStrings, valueStrings.indices.contains(index) {
            return valueStrings[index]
        }
        return String(index)
    }
}

struct ParameterDrag: ViewModifier {
    let param: ObservableAUParameter
    let scale: ParameterScale
    @State private var startNormalized: Float?

    func body(content: Content) -> some View {
        content
            .contentShape(Rectangle())
            .gesture(
                DragGesture(minimumDistance: 1)
                    .onChanged { drag in
                        if startNormalized == nil {
                            startNormalized = scale.normalized(param.value)
                            param.onEditingChanged(true)
                        }
                        let normalized = (startNormalized ?? 0) - Float(drag.translation.height) / 100
                        param.value = scale.value(min(max(normalized, 0), 1))
                    }
                    .onEnded { _ in
                        startNormalized = nil
                        param.onEditingChanged(false)
                    }
            )
    }
}

struct ArcShape: Shape {
    let value: CGFloat
    let radius: CGFloat

    func path(in rect: CGRect) -> Path {
        let center = CGPoint(x: rect.midX, y: rect.midY)
        let startTurns: CGFloat = 0.625
        let arcLength = -0.75 * value
        let count = max(Int((abs(arcLength) / 0.03).rounded(.up)), 1)
        var path = Path()
        for i in 0...count {
            let t = CGFloat(i) / CGFloat(count)
            let angle = (startTurns + arcLength * t) * 2 * .pi
            let point = CGPoint(x: center.x + radius * cos(angle), y: center.y - radius * sin(angle))
            if i == 0 {
                path.move(to: point)
            } else {
                path.addLine(to: point)
            }
        }
        return path
    }
}

struct ArcKnob: View {
    let param: ObservableAUParameter
    let scale: ParameterScale
    let center: CGPoint

    private let radius: CGFloat = 140.0 / 2.0 / 4.0
    private let strokeWidth: CGFloat = 5.0

    var body: some View {
        ArcShape(value: CGFloat(scale.normalized(param.value)), radius: radius - strokeWidth - 2.0)
            .stroke(Color(red: 1, green: 1, blue: 0), lineWidth: strokeWidth)
            .frame(width: radius * 2, height: radius * 2)
            .modifier(ParameterDrag(param: param, scale: scale))
            .position(center)
    }
}

struct TextSlider: View {
    let param: ObservableAUParameter
    let scale: ParameterScale
    let location: CGRect

    var body: some View {
        Text(scale.text(param.value))
            .font(.custom("DeterminationMono", fixedSize: 16))
            .foregroundColor(.white)
            .frame(width: location.width, height: location.height)
            .clipped()
            .modifier(ParameterDrag(param: param, scale: scale))
            .position(x: location.midX, y: location.midY)
    }
}
