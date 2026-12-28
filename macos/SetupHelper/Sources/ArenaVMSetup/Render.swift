// `--render <png> [--folder <folder>]`: draw the window into an image file, for looking at it
// without putting it on screen. The window is never ordered in and the app takes no Dock icon.
import SwiftUI

@MainActor
enum Render {
    static func run() {
        let application = NSApplication.shared
        application.setActivationPolicy(.prohibited)
        Task {
            do {
                try await draw()
                exit(0)
            } catch {
                FileHandle.standardError.write(Data("render: \(error.localizedDescription)\n".utf8))
                exit(1)
            }
        }
        application.run()
    }

    private static func value(_ name: String) -> String? {
        let arguments = CommandLine.arguments
        guard let index = arguments.firstIndex(of: name), arguments.indices.contains(index + 1) else { return nil }
        return arguments[index + 1]
    }

    private static func draw() async throws {
        guard let output = value("--render") else { throw EngineError(message: "--render needs a file name") }
        let model = Model()
        await model.start()
        if let folder = value("--folder") { await model.choose(URL(fileURLWithPath: folder, isDirectory: true)) }
        let view = NSHostingView(rootView: SetupView(model: model).background(Color(nsColor: .windowBackgroundColor)))
        view.appearance = NSAppearance(named: .aqua)
        view.frame = NSRect(origin: .zero, size: view.fittingSize)
        let window = NSWindow(contentRect: view.frame, styleMask: [.titled], backing: .buffered, defer: false)
        window.appearance = view.appearance
        window.contentView = view
        view.layoutSubtreeIfNeeded()
        try await Task.sleep(for: .milliseconds(200))
        guard let image = view.bitmapImageRepForCachingDisplay(in: view.bounds) else { throw EngineError(message: "no image") }
        view.cacheDisplay(in: view.bounds, to: image)
        guard let png = image.representation(using: .png, properties: [:]) else { throw EngineError(message: "no image") }
        try png.write(to: URL(fileURLWithPath: output))
    }
}
