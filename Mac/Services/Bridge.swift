import Foundation

struct Frame: Sendable {
    let source: URL
    let relative: String
    let star: Bool
}

enum Bridge {
    struct Failure: LocalizedError {
        let message: String
        var errorDescription: String? { message }
    }

    static func run(_ arguments: [String]) async throws -> (Bool, String) {
        guard let executable = Bundle.main.url(forAuxiliaryExecutable: "he-bridge") else {
            throw Failure(message: "The converter is missing from the app bundle.")
        }
        let task = Process()
        let pipe = Pipe()
        task.executableURL = executable
        task.arguments = arguments
        task.standardOutput = pipe
        task.standardError = pipe
        task.standardInput = FileHandle.nullDevice
        try task.run()
        let data = pipe.fileHandleForReading.readDataToEndOfFile()
        task.waitUntilExit()
        return (task.terminationStatus == 0, String(decoding: data, as: UTF8.self))
    }

    static func files(in folder: URL) async throws -> [URL] {
        var failure: Error?
        let keys: Set<URLResourceKey> = [.isRegularFileKey, .isSymbolicLinkKey]
        guard let files = FileManager.default.enumerator(at: folder, includingPropertiesForKeys: Array(keys),
            options: [.skipsHiddenFiles, .skipsPackageDescendants], errorHandler: { _, error in
                failure = error
                return false
            }) else { throw Failure(message: "Cannot open the source folder.") }
        var result = [URL]()
        while let file = files.nextObject() as? URL {
            if file.pathExtension.lowercased() != "nef" { continue }
            let attrs = try file.resourceValues(forKeys: keys)
            if attrs.isRegularFile == true && attrs.isSymbolicLink != true { result.append(file) }
        }
        if let failure { throw failure }
        return result.sorted { $0.path < $1.path }
    }

    static func convert(_ frame: Frame, to destination: URL) async throws -> Bool {
        let fm = FileManager.default
        let output = destination.appendingPathComponent(frame.relative).deletingPathExtension().appendingPathExtension("dng")
        let parent = output.deletingLastPathComponent()
        var ancestor = parent
        while !fm.fileExists(atPath: ancestor.path) && ancestor.pathComponents.count > destination.pathComponents.count {
            ancestor = ancestor.deletingLastPathComponent()
        }
        guard ancestor.resolvingSymlinksInPath().pathComponents.starts(with: destination.pathComponents) else {
            throw Failure(message: "Destination contains an external link.")
        }
        try fm.createDirectory(at: parent, withIntermediateDirectories: true)
        if fm.fileExists(atPath: output.path) { return false }
        let (ok, log) = try await run([frame.source.path, output.path])
        guard ok else { throw Failure(message: log.split(separator: "\n").last.map(String.init) ?? "Conversion failed.") }
        return true
    }
}
