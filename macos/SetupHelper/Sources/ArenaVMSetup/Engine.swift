// Runs the engine's setup commands (src/setup.rs, src/games/alice/data_setup.rs) and decodes their JSON.
// All the data rules live in the engine; this file only starts it and reads lines.
import AppKit
import Foundation

struct Report: Decodable, Sendable, Equatable {
    var ok: Bool
    var base: String?
    var managed: Bool
    var language: String?
    var languages: [String]
    var maps: Int
    var problems: [String]
    var warnings: [String]
}

/// A game's row, as its package declares it.
struct Game: Decodable, Sendable {
    var name: String
    var playable: String
    var shop: String?
    var not_sold: String?
    var download: Bool
}

struct GameList: Decodable, Sendable {
    var games: [Game]
}

/// What a folder holds: the game to say was found, or why the folder can't be used.
struct Verdict: Decodable, Sendable {
    var ok: Bool
    var folder: String?
    var download: Bool
    var message: String
}

struct LanguageInfo: Decodable, Sendable, Hashable {
    var code: String
    var name: String
}

struct SetupInfo: Decodable, Sendable {
    var title: String
    var question: String
    var archive_name: String
    var url: String
    var page: String
    var bytes: Int64
    var sha256: String
    var languages: [LanguageInfo]
}

private struct Line: Decodable {
    var progress: String?
    var percent: Int?
    var done: Bool?
    var report: Report?
    var error: String?
}

struct EngineError: LocalizedError {
    var message: String
    var errorDescription: String? { message }
}

/// Where the engine and the player's data folder are.
struct Engine: Sendable {
    let executable: URL
    let home: URL

    static func locate() throws -> Engine {
        let env = ProcessInfo.processInfo.environment
        let fm = FileManager.default
        // Installed: ArenaVM-<game>.app/Contents/Helpers/ArenaVM Setup.app
        let contents = Bundle.main.bundleURL.deletingLastPathComponent().deletingLastPathComponent()
        let bundled = contents.appendingPathComponent("MacOS/arenavm")
        let executable: URL
        if let path = env["ARENAVM_ENGINE"], !path.isEmpty {
            executable = URL(fileURLWithPath: path)
        } else if contents.lastPathComponent == "Contents" && fm.isExecutableFile(atPath: bundled.path) {
            executable = bundled
        } else {
            throw EngineError(message: "Cannot find the game. Set ARENAVM_ENGINE to target/release/arenavm when running the window on its own.")
        }
        // The game passes its folder; run on its own, the window uses the current one.
        let home = URL(fileURLWithPath: env["ARENAVM_HOME"].flatMap { $0.isEmpty ? nil : $0 } ?? fm.currentDirectoryPath,
                       isDirectory: true)
        try fm.createDirectory(at: home.appendingPathComponent("private"), withIntermediateDirectories: true)
        return Engine(executable: executable, home: home)
    }

    var privateFolder: URL { home.appendingPathComponent("private", isDirectory: true) }

    private func process(_ arguments: [String]) -> (Process, Pipe) {
        let process = Process()
        process.executableURL = executable
        process.arguments = arguments
        process.currentDirectoryURL = home
        var env = ProcessInfo.processInfo.environment
        env["ARENAVM_HOME"] = home.path
        process.environment = env
        let pipe = Pipe()
        process.standardOutput = pipe
        process.standardError = Pipe()
        return (process, pipe)
    }

    /// Run a one-shot command (`--setup-info`, `--check-data`) and decode its output.
    func run<T: Decodable & Sendable>(_ arguments: [String], as type: T.Type) async throws -> T {
        let (process, pipe) = process(arguments)
        try process.run()
        let data = try await Task.detached { try pipe.fileHandleForReading.readToEnd() ?? Data() }.value
        process.waitUntilExit()
        do {
            return try JSONDecoder().decode(T.self, from: data)
        } catch {
            throw EngineError(message: "The game did not answer the setup check (exit \(process.terminationStatus)).")
        }
    }

    /// Run `--setup-data` / `--set-language`, reporting each progress line.
    func stream(_ arguments: [String], cancelFile: URL,
                progress: @escaping @Sendable @MainActor (String, Double?) -> Void) async throws -> Report {
        let (process, pipe) = process(arguments + ["--cancel-file", cancelFile.path])
        try process.run()
        var final: Line?
        for try await text in pipe.fileHandleForReading.bytes.lines {
            guard let line = try? JSONDecoder().decode(Line.self, from: Data(text.utf8)) else { continue }
            if let message = line.progress {
                await progress(message, line.percent.map { Double($0) / 100 })
            }
            if line.done != nil { final = line }
        }
        process.waitUntilExit()
        if let report = final?.report, final?.done == true { return report }
        throw EngineError(message: final?.error ?? "Setup stopped unexpectedly (exit \(process.terminationStatus)).")
    }
}
