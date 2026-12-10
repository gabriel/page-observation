use crate::PageObservation;
use std::{ptr, slice};

#[repr(C)]
pub struct PageObservationResult {
    status: i32,
    data: *mut u8,
    len: usize,
}

fn result(status: i32, text: String) -> PageObservationResult {
    let bytes = text.into_bytes().into_boxed_slice();
    let len = bytes.len();
    PageObservationResult {
        status,
        data: Box::into_raw(bytes).cast(),
        len,
    }
}

// The caller supplies a readable buffer for the duration of the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn page_observation_render_tree(
    data: *const u8,
    len: usize,
) -> PageObservationResult {
    if data.is_null() || len > 4 * 1024 * 1024 {
        return result(1, "Expected a non-null JSON buffer of at most 4 MiB".into());
    }
    let bytes = unsafe { slice::from_raw_parts(data, len) };
    match serde_json::from_slice::<PageObservation>(bytes) {
        Ok(page) => match page.render_tree() {
            Ok(tree) => result(0, tree),
            Err(error) => result(2, error.into()),
        },
        Err(error) => result(2, error.to_string()),
    }
}

// The caller transfers the unmodified result back exactly once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn page_observation_result_free(result: PageObservationResult) {
    unsafe {
        drop(Box::from_raw(ptr::slice_from_raw_parts_mut(
            result.data,
            result.len,
        )))
    };
}
