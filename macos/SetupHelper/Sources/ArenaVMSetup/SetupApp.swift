// The set-up window: every game and where to get it, and the folder of the player's copy.
// What a row says and whether a folder holds a game come from the engine; this file names none.
import SwiftUI

@main
enum Main {
    static func main() {
        // `--render` draws the window into an image and never shows it (Render.swift).
        if CommandLine.arguments.contains("--render") {
            Render.run()
        } else {
            SetupApp.main()
        }
    }
}

final class AppDelegate: NSObject, NSApplicationDelegate {
    func applicationDidFinishLaunching(_ notification: Notification) {
        // Also correct when run as a bare executable during development.
        NSApp.setActivationPolicy(.regular)
    }
    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool { true }
}

struct SetupApp: App {
    @NSApplicationDelegateAdaptor(AppDelegate.self) private var delegate
    @State private var model = Model()

    var body: some Scene {
        Window("ArenaVM Setup", id: "setup") {
            SetupView(model: model)
                .task {
                    bringToFront()
                    await model.start()
                }
        }
        .windowResizability(.contentSize)
    }
}

/// The game opens Setup from the background, where macOS will not activate a new app on
/// request alone. Ordering the window explicitly keeps it above other apps' windows.
@MainActor
private func bringToFront() {
    NSApp.activate()
    for window in NSApp.windows {
        window.makeKeyAndOrderFront(nil)
        window.orderFrontRegardless()
    }
}

struct SetupView: View {
    @Bindable var model: Model
    @State private var dropping = false

    var body: some View {
        VStack(alignment: .leading, spacing: 16) {
            VStack(alignment: .leading, spacing: 4) {
                Text("Choose your game").font(.title2.bold()).accessibilityAddTraits(.isHeader)
                Text("ArenaVM plays games from your own copy. It holds none itself.")
                    .foregroundStyle(.secondary)
            }
            VStack(spacing: 10) {
                ForEach(model.games, id: \.name) { row($0) }
            }
            Divider()
            Button("Choose Folder…") { model.chooseFolder() }
                .disabled(model.busy || model.engine == nil)
                .accessibilityHint("Choose the folder you copied your game into")
            message
            if model.showsLanguage { languagePicker }
            if model.busy { progress }
            HStack {
                Spacer()
                Button("Quit") { NSApp.terminate(nil) }
                    .keyboardShortcut(.cancelAction)
                Button("Play") { model.play() }
                    .keyboardShortcut(.defaultAction)
                    .disabled(!model.canPlay)
            }
        }
        .padding(24)
        .frame(width: 560)
        .overlay {
            if dropping {
                RoundedRectangle(cornerRadius: 12).stroke(.tint, lineWidth: 3).padding(4)
            }
        }
        .dropDestination(for: URL.self) { urls, _ in
            guard let url = urls.first, !model.busy else { return false }
            model.take(url)
            return true
        } isTargeted: { dropping = $0 }
    }

    private func row(_ game: Game) -> some View {
        HStack {
            VStack(alignment: .leading, spacing: 2) {
                Text(game.name).bold()
                Text(game.playable).font(.caption).foregroundStyle(.secondary)
            }
            Spacer()
            if let words = game.not_sold {
                Text(words).font(.caption).foregroundStyle(.secondary)
            }
            if game.shop != nil {
                Button("Buy at GOG…") { model.openShop(game) }
                    .accessibilityLabel("Buy \(game.name) at GOG")
                    .accessibilityHint("Opens its page in your browser")
            }
            if game.download {
                Button("Download…") { model.download() }
                    .disabled(model.busy || model.info == nil)
                    .accessibilityLabel("Download \(game.name)")
            }
        }
    }

    @ViewBuilder private var message: some View {
        if let error = model.error {
            said(error, "exclamationmark.triangle.fill", .red)
        } else if let verdict = model.verdict {
            said(verdict.message, verdict.ok ? "checkmark.circle.fill" : "exclamationmark.triangle.fill",
                 verdict.ok ? .green : .red)
        }
    }

    private func said(_ text: String, _ symbol: String, _ colour: Color) -> some View {
        Label(text, systemImage: symbol)
            .foregroundStyle(colour)
            .textSelection(.enabled)
            .fixedSize(horizontal: false, vertical: true)
    }

    private var languagePicker: some View {
        HStack {
            Picker("Language", selection: $model.language) {
                ForEach(model.languages, id: \.code) { language in
                    Text(language.name).tag(language.code)
                }
            }
            .frame(maxWidth: 300)
            Button("Apply Language") { model.applyLanguage() }
                .disabled(!model.canApplyLanguage)
        }
    }

    private var progress: some View {
        VStack(alignment: .leading, spacing: 6) {
            if let fraction = model.fraction {
                ProgressView(value: fraction)
            } else {
                ProgressView().progressViewStyle(.linear)
            }
            HStack {
                Text(model.message).font(.callout).foregroundStyle(.secondary)
                Spacer()
                Button("Cancel") { model.cancel() }
            }
        }
    }
}
