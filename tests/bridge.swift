import CPageObservation
import Foundation

func read(_ data: Data) -> (Int32, String) {
    data.withUnsafeBytes { input in
        let result = page_observation_read(input.bindMemory(to: UInt8.self).baseAddress, input.count)
        defer { page_observation_free(result) }
        return (result.status, String(decoding: UnsafeBufferPointer(start: result.data, count: result.len), as: UTF8.self))
    }
}

let (status, text) = read(try Data(contentsOf: URL(fileURLWithPath: CommandLine.arguments[1])))
precondition(status == 0 && text.hasPrefix("# Shop"))
precondition(read(Data("{}".utf8)).0 == 2)
