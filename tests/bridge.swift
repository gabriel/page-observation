import CPageObservation
import Foundation

func read(_ data: Data) -> (Int32, String) {
    data.withUnsafeBytes { input in
        let result = page_observation_render_tree(input.bindMemory(to: UInt8.self).baseAddress, input.count)
        defer { page_observation_result_free(result) }
        return (result.status, String(decoding: UnsafeBufferPointer(start: result.data, count: result.len), as: UTF8.self))
    }
}

let checkout = try Data(contentsOf: URL(fileURLWithPath: CommandLine.arguments[1]))
let (status, tree) = read(checkout)
precondition(status == 0 && tree.contains(#"    button "Place order" [ref="e14"] [state.disabled=true]"#))
let duplicate = String(decoding: checkout, as: UTF8.self).replacingOccurrences(of: #""e14""#, with: #""e13""#)
precondition(read(Data(duplicate.utf8)).0 == 2)
precondition(read(Data("{}".utf8)).0 == 2)
