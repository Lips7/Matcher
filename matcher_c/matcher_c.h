#pragma once

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

// Strings passed to this API must be NUL-terminated UTF-8.
// Do not modify result fields or pointers.
// All handles and allocated results must be freed exactly once with their
// corresponding free function. Free functions accept NULL.
typedef struct Matcher Matcher;
typedef struct MatcherBuilder MatcherBuilder;

typedef uint16_t Transform;
#define TRANSFORM_NONE 1
#define TRANSFORM_VARIANT_NORM 2
#define TRANSFORM_DELETE 4
#define TRANSFORM_NORMALIZE 8
#define TRANSFORM_DELETE_NORMALIZE 12
#define TRANSFORM_VARIANT_NORM_DELETE_NORMALIZE 14
#define TRANSFORM_ROMANIZE 16
#define TRANSFORM_ROMANIZE_CHAR 32
#define TRANSFORM_EMOJI_NORM 64
#define TRANSFORM_DIACRITIC 128
#define TRANSFORM_CONFUSABLE 256
#define TRANSFORM_NUMBER 512

typedef struct {
  uint32_t id;
  size_t start;
  size_t end;
} MatcherMatch;

// Empty lists have len == 0 and items == NULL.
typedef struct {
  size_t len;
  uint32_t *items;
} MatcherIdList;

typedef struct {
  size_t len;
  MatcherMatch *items;
} MatcherMatchList;

typedef struct {
  uint32_t id;
  Transform transform;
  uint8_t *expression;
  size_t expression_len;
} MatcherRule;

typedef struct {
  bool found;
  uint32_t id;
} MatcherOptionalId;

typedef struct {
  bool found;
  MatcherMatch value;
} MatcherOptionalMatch;

const char *matcher_version(void); // Static string, never free.

// build consumes the builder even on failure. Free an unused builder.
MatcherBuilder *matcher_builder_new(void);
bool matcher_builder_add_rule(MatcherBuilder *, uint32_t id, Transform,
                              const char *expression);
// Adds literal text, including any rule syntax characters.
bool matcher_builder_add_literal(MatcherBuilder *, uint32_t id, Transform,
                                 const char *literal);
Matcher *matcher_builder_build(MatcherBuilder *);
void matcher_builder_free(MatcherBuilder *);

// JSON maps transform bits to objects mapping IDs to expressions.
// Duplicate IDs across transforms fail construction. Returns NULL on error.
Matcher *matcher_new(const char *json);
void matcher_free(Matcher *);
size_t matcher_heap_bytes(const Matcher *); // Approximate owned heap bytes.

// false means no match or invalid input. Outputs are written only on success.
bool matcher_is_match(const Matcher *, const char *text);
bool matcher_find_any(const Matcher *, const char *text, uint32_t *out);
bool matcher_find(const Matcher *, const char *text, MatcherMatch *out);

// Results are unordered. find_all returns one earliest proof per rule.
// NULL indicates invalid input or failure. Offsets are UTF-8 byte offsets.
MatcherIdList *matcher_match_ids(const Matcher *, const char *text);
MatcherMatchList *matcher_find_all(const Matcher *, const char *text);

// Returns an owned copy or NULL for an unknown ID. expression_len excludes
// the trailing NUL. Use the length if the expression contains embedded NULs.
MatcherRule *matcher_rule(const Matcher *, uint32_t id);
void matcher_rule_free(MatcherRule *);
void matcher_id_list_free(MatcherIdList *);
void matcher_match_list_free(MatcherMatchList *);

// Batch outputs contain count elements in input order. NULL indicates
// failure or count == 0. All input strings must be valid.
bool *matcher_batch_is_match(const Matcher *, const char *const *texts, size_t count);
MatcherOptionalId *matcher_batch_find_any(const Matcher *, const char *const *texts, size_t count);
MatcherOptionalMatch *matcher_batch_find(const Matcher *, const char *const *texts, size_t count);
MatcherIdList *matcher_batch_match_ids(const Matcher *, const char *const *texts, size_t count);
MatcherMatchList *matcher_batch_find_all(const Matcher *, const char *const *texts, size_t count);

void matcher_bool_array_free(bool *, size_t count);
void matcher_optional_id_array_free(MatcherOptionalId *, size_t count);
void matcher_optional_match_array_free(MatcherOptionalMatch *, size_t count);
void matcher_id_lists_free(MatcherIdList *, size_t count);
void matcher_match_lists_free(MatcherMatchList *, size_t count);

#ifdef __cplusplus
}
#endif
