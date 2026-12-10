use crate::{PageObservation, agent_tree};
use std::{ptr, slice};

#[repr(C)]
pub struct ReadResult {
    status: i32,
    data: *mut u8,
    len: usize,
}

fn result(status: i32, text: String) -> ReadResult {
    let bytes = text.into_bytes().into_boxed_slice();
    let len = bytes.len();
    ReadResult {
        status,
        data: Box::into_raw(bytes).cast(),
        len,
    }
}

// The caller supplies a readable buffer for the duration of the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn page_observation_read(data: *const u8, len: usize) -> ReadResult {
    if data.is_null() || len > 4 * 1024 * 1024 {
        return result(1, "Expected a non-null JSON buffer of at most 4 MiB".into());
    }
    let bytes = unsafe { slice::from_raw_parts(data, len) };
    match serde_json::from_slice::<PageObservation>(bytes) {
        Ok(page) => match agent_tree(&page) {
            Ok(tree) => result(0, tree),
            Err(error) => result(2, error.into()),
        },
        Err(error) => result(2, error.to_string()),
    }
}

// The caller transfers the unmodified result back exactly once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn page_observation_free(result: ReadResult) {
    unsafe {
        drop(Box::from_raw(ptr::slice_from_raw_parts_mut(
            result.data,
            result.len,
        )))
    };
}
