import SwiftUI
import CoreText

let NyasynthScreenSize = CGSize(width: 450, height: 300)

struct NyasynthLayout {
    let meowAttack: CGPoint
    let meowDecay: CGPoint
    let meowSustain: CGPoint
    let meowRelease: CGPoint
    let vibratoAttack: CGPoint
    let vibratoAmount: CGPoint
    let vibratoSpeed: CGRect
    let portamentoTime: CGPoint
    let noiseMix: CGPoint
    let chorusMix: CGPoint
    let pitchBend: CGRect
    let polycatButton: CGRect
    let polycatOn: CGRect
    let catImage: CGRect
    let nyasynthLogo: CGRect

    init(spineJSON: Data) {
        let root = try! JSONSerialization.jsonObject(with: spineJSON) as! [String: Any]
        let skins = root["skins"] as! [String: Any]
        let defaults = skins["default"] as! [String: Any]

        func data(_ key: String) -> (x: CGFloat, y: CGFloat, width: CGFloat, height: CGFloat) {
            let outer = defaults[key] as! [String: Any]
            let inner = outer[key] as! [String: Any]
            func number(_ name: String) -> CGFloat {
                CGFloat((inner[name] as! NSNumber).doubleValue)
            }
            return (number("x"), number("y"), number("width"), number("height"))
        }

        let background = data("background")
        let xScale = NyasynthScreenSize.width / background.width
        let yScale = NyasynthScreenSize.height / background.height

        func center(_ key: String) -> CGPoint {
            let d = data(key)
            return CGPoint(x: d.x * xScale, y: (background.height - d.y) * yScale)
        }

        func rect(_ key: String) -> CGRect {
            let d = data(key)
            let c = center(key)
            let size = CGSize(width: d.width * xScale, height: d.height * yScale)
            return CGRect(x: c.x - size.width / 2, y: c.y - size.height / 2, width: size.width, height: size.height)
        }

        meowAttack = center("Meow Attack Knob")
        meowDecay = center("Meow Decay Knob")
        meowSustain = center("Meow Sustain Knob")
        meowRelease = center("Meow Release Knob")
        vibratoAttack = center("Vibrato Attack Knob")
        vibratoAmount = center("Vibrato Amount Knob")
        vibratoSpeed = rect("Vibrato Speed Emboss")
        portamentoTime = center("Portamento Knob")
        noiseMix = center("Noise Knob")
        chorusMix = center("Chorus Knob")
        pitchBend = rect("Pitchbend Emboss")
        polycatButton = rect("Polycat BG")
        polycatOn = rect("POLYCAT ON")
        catImage = rect("Image Emboss").insetBy(dx: 10, dy: 10)
        nyasynthLogo = rect("Logo Bg")
    }
}

@MainActor
final class NyasynthAssets {
    static let shared = NyasynthAssets()

    let layout: NyasynthLayout
    let background: PlatformImage
    let polycatOn: PlatformImage
    let cats: [[PlatformImage]]
    let credits: String

    private init() {
        let directory = Bundle(for: NyasynthExtensionAudioUnit.self).resourceURL!.appendingPathComponent("assets")

        func image(_ path: String) -> PlatformImage {
            guard let data = try? Data(contentsOf: directory.appendingPathComponent(path)) else {
                return PlatformImage()
            }
            return PlatformImage(data: data) ?? PlatformImage()
        }

        layout = NyasynthLayout(spineJSON: try! Data(contentsOf: directory.appendingPathComponent("Spine.json")))
        background = image("ui_2x_v2.png")
        polycatOn = image("POLYCAT ON.png")
        credits = (try? String(contentsOf: directory.appendingPathComponent("credits.txt"), encoding: .utf8)) ?? ""
        cats = [
            (0...9).map { image("cat-imgs/baksik/\($0).png") },
            [8, 10, 13, 16, 19, 22, 24, 26, 28, 30].map { image("cat-imgs/severian/out\($0).png") },
            (0...9).map { image("cat-imgs/chrysi/\($0).png") },
        ]

        CTFontManagerRegisterFontsForURL(directory.appendingPathComponent("DTM-Mono.otf") as CFURL, .process, nil)
    }

    func catFrame(set: Int, envelope: Float) -> PlatformImage {
        let frames = cats[set]
        let index = Int((envelope * Float(frames.count - 1)).rounded(.down))
        return frames[min(max(index, 0), frames.count - 1)]
    }
}
