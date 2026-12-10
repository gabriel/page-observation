#pragma once
#include <stddef.h>
#include <stdint.h>

/* data points to len bytes of UTF-8 tree text (status 0) or error text
   (status 1 for an invalid buffer, 2 for an invalid snapshot). */
typedef struct { int32_t status; uint8_t *data; size_t len; } PageObservationResult;

/* Supply a non-null, readable buffer containing at most 4 MiB of snapshot JSON.
   The result owns its bytes, including on error. Use len to read them. */
PageObservationResult page_observation_render_tree(const uint8_t *json, size_t length);

/* Release the unmodified result exactly once, after copying any needed bytes. */
void page_observation_result_free(PageObservationResult result);
