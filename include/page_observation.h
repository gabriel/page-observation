#pragma once
#include <stddef.h>
#include <stdint.h>

/* Status 0 contains a UTF-8 agent tree, 1 invalid buffer, 2 invalid snapshot.
   Copy the length-delimited bytes before freeing the result exactly once. */
typedef struct { int32_t status; uint8_t *data; size_t len; } PageObservationResult;
PageObservationResult page_observation_read(const uint8_t *json, size_t length);
void page_observation_free(PageObservationResult result);
