// State and actions for the Setup window. Data rules stay in the engine (Engine.swift).
import AppKit
import Observation

@MainActor @Observable
final class Model {
    var engine: Engine?
    var games: [Game] = []
    var info: SetupInfo?
    /// What the engine says about the chosen folder; nil while none is chosen.
    var verdict: Verdict?
    /// Languages of the chosen folder, for the game whose set-up has them.
    var report: Report?
    var language = "en"
    var busy = false
    var message = ""
    var fraction: Double?
    var error: String?
    private var cancelFile: URL?

    func start() async {
        do {
            let engine = try Engine.locate()
            self.engine = engine
            games = try await engine.run(["--setup-games"], as: GameList.self).games
            info = try await engine.run(["--setup-info"], as: SetupInfo.self)
            // The remembered folder, when Setup was opened with Option held.
            await show(try await engine.run(["--setup-folder"], as: Verdict?.self))
        } catch {
            self.error = error.localizedDescription
        }
    }

    var canPlay: Bool { !busy && verdict?.ok == true }

    private func show(_ verdict: Verdict?) async {
        self.verdict = verdict
        report = nil
        guard let engine, let verdict, verdict.download, let folder = verdict.folder else { return }
        report = try? await engine.run(["--check-data", folder], as: Report.self)
        if let active = report?.language { language = active }
    }

    /// Ask the engine what `folder` holds. A folder it turns down is not remembered.
    func choose(_ folder: URL) async {
        guard let engine else { return }
        error = nil
        do {
            await show(try await engine.run(["--setup-folder", folder.path], as: Verdict?.self))
        } catch {
            self.error = error.localizedDescription
        }
    }

    /// A folder or an archive, from the panel or dropped on the window.
    func take(_ url: URL) {
        if url.hasDirectoryPath || (try? url.resourceValues(forKeys: [.isDirectoryKey]).isDirectory) == true {
            Task { await choose(url) }
        } else {
            work { engine, cancel in try await self.importArchive(url, engine, cancel) }
        }
    }

    func chooseFolder() {
        let panel = NSOpenPanel()
        panel.message = "Choose the folder you copied your game into, or a .7z or .zip archive of it."
        panel.canChooseDirectories = true
        panel.canChooseFiles = true
        panel.allowedContentTypes = [.init(filenameExtension: "7z")!, .zip]
        if panel.runModal() == .OK, let url = panel.url { take(url) }
    }

    /// Shop pages open in the default browser, over HTTPS, and only from their button.
    func openShop(_ game: Game) {
        guard let page = game.shop, let url = URL(string: page), url.scheme == "https" else { return }
        NSWorkspace.shared.open(url)
    }

    /// Ask for consent on every download start, defaulting to No. The words are the engine's.
    func download() {
        guard let info else { return }
        let alert = NSAlert()
        alert.messageText = info.title
        alert.informativeText = info.question
        alert.addButton(withTitle: "Don't Download")
        alert.addButton(withTitle: "I'm Entitled, Download")
        guard alert.runModal() == .alertSecondButtonReturn else { return }
        work { engine, cancel in
            let cancelPath = cancel.path
            let archive = try await Downloader.fetch(info, into: engine.privateFolder.appendingPathComponent("downloads"),
                                                     isCancelled: { FileManager.default.fileExists(atPath: cancelPath) }) { text, value in
                Task { @MainActor in
                    self.message = text
                    self.fraction = value
                }
            }
            try await self.importArchive(archive, engine, cancel)
        }
    }

    private func importArchive(_ archive: URL, _ engine: Engine, _ cancel: URL) async throws {
        let report = try await stream(["--setup-data", archive.path], engine, cancel)
        if let base = report.base { await choose(URL(fileURLWithPath: base, isDirectory: true)) }
    }

    private func stream(_ arguments: [String], _ engine: Engine, _ cancel: URL) async throws -> Report {
        try await engine.stream(arguments, cancelFile: cancel) { text, value in
            self.message = text
            self.fraction = value
        }
    }

    // Languages, for data that has more than one.

    var languages: [LanguageInfo] {
        (info?.languages ?? []).filter { report?.languages.contains($0.code) == true }
    }

    var showsLanguage: Bool { canPlay && languages.count > 1 }

    var canApplyLanguage: Bool { !busy && report != nil && report?.language != language }

    func applyLanguage() {
        guard let report, let base = report.base else { return }
        // Data outside the player's folder is left alone: changing its language imports a copy.
        let arguments = report.managed
            ? ["--set-language", language]
            : ["--setup-data", base, "--language", language]
        work { engine, cancel in
            let changed = try await self.stream(arguments, engine, cancel)
            if let base = changed.base { await self.choose(URL(fileURLWithPath: base, isDirectory: true)) }
        }
    }

    func cancel() {
        guard let cancelFile else { return }
        FileManager.default.createFile(atPath: cancelFile.path, contents: nil)
        message = "Cancelling..."
    }

    /// Hand the folder to the game, which checks it again and remembers it.
    func play() {
        guard let engine, let folder = verdict?.folder, canPlay else { return }
        let arguments = CommandLine.arguments
        let result = arguments.firstIndex(of: "--result").flatMap { arguments.indices.contains($0 + 1) ? arguments[$0 + 1] : nil }
        let file = result.map { URL(fileURLWithPath: $0) } ?? engine.privateFolder.appendingPathComponent("data-path.txt")
        do {
            try "\(folder)\n".write(to: file, atomically: true, encoding: .utf8)
        } catch {
            self.error = error.localizedDescription
            return
        }
        NSApp.terminate(nil)
    }

    private func work(_ body: @escaping @MainActor (Engine, URL) async throws -> Void) {
        guard let engine, !busy else { return }
        busy = true
        error = nil
        message = "Starting..."
        fraction = nil
        let cancel = FileManager.default.temporaryDirectory.appendingPathComponent("arenavm-setup-cancel-\(UUID().uuidString)")
        cancelFile = cancel
        Task {
            do { try await body(engine, cancel) } catch { self.error = error.localizedDescription }
            try? FileManager.default.removeItem(at: cancel)
            cancelFile = nil
            busy = false
        }
    }
}
