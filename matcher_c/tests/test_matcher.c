#include "../matcher_c.h"
#include <assert.h>
#include <string.h>

int main(void) {
  MatcherBuilder *b = matcher_builder_new();
  assert(b);
  assert(matcher_builder_add_rule(b, UINT32_MAX, TRANSFORM_DELETE, "ab"));
  assert(matcher_builder_add_rule(b, 0, TRANSFORM_NONE, "cat|dog"));
  Matcher *m = matcher_builder_build(b);
  assert(m);
  assert(matcher_heap_bytes(m) > 0);
  assert(matcher_is_match(m, "中a-b"));
  assert(!matcher_is_match(m, "nothing"));
  uint32_t id = 42;
  assert(matcher_find_any(m, "a-b", &id) && id == UINT32_MAX);
  assert(!matcher_find_any(m, "nothing", &id) && id == UINT32_MAX);
  MatcherMatch hit;
  assert(matcher_find(m, "中a-b", &hit));
  assert(hit.id == UINT32_MAX && hit.start == 3 && hit.end == 6);
  MatcherIdList *ids = matcher_match_ids(m, "a-b cat dog");
  assert(ids && ids->len == 2);
  matcher_id_list_free(ids);
  MatcherMatchList *hits = matcher_find_all(m, "a-b cat dog");
  assert(hits && hits->len == 2);
  matcher_match_list_free(hits);
  ids = matcher_match_ids(m, "nothing");
  assert(ids && !ids->len && !ids->items);
  matcher_id_list_free(ids);
  MatcherRule *rule = matcher_rule(m, UINT32_MAX);
  assert(rule && rule->transform == TRANSFORM_DELETE && rule->expression_len == 2);
  assert(memcmp(rule->expression, "ab", 2) == 0);
  matcher_rule_free(rule);
  assert(!matcher_rule(m, 42));
  const char *texts[] = {"a-b", "nothing", "dog"};
  bool *bs = matcher_batch_is_match(m, texts, 3);
  assert(bs && bs[0] && !bs[1] && bs[2]);
  matcher_bool_array_free(bs, 3);
  MatcherOptionalId *any = matcher_batch_find_any(m, texts, 3);
  assert(any && any[0].found && any[0].id == UINT32_MAX && !any[1].found && any[2].found && any[2].id == 0);
  matcher_optional_id_array_free(any, 3);
  MatcherOptionalMatch *found = matcher_batch_find(m, texts, 3);
  assert(found && found[0].found && !found[1].found && found[2].found);
  matcher_optional_match_array_free(found, 3);
  MatcherIdList *lists = matcher_batch_match_ids(m, texts, 3);
  assert(lists && lists[0].len == 1 && lists[1].len == 0 && lists[2].len == 1);
  matcher_id_lists_free(lists, 3);
  MatcherMatchList *all = matcher_batch_find_all(m, texts, 3);
  assert(all && all[0].len == 1 && all[1].len == 0 && all[2].len == 1);
  matcher_match_lists_free(all, 3);
  const char *invalid[] = {NULL};
  assert(!matcher_batch_is_match(m, invalid, 1));
  assert(!matcher_match_ids(m, NULL));
  const char invalid_utf8[] = {(char)0xff, 0};
  const char *bad_utf8[] = {"cat", invalid_utf8};
  assert(!matcher_is_match(m, invalid_utf8));
  assert(!matcher_find(m, invalid_utf8, &hit));
  assert(!matcher_match_ids(m, invalid_utf8));
  assert(!matcher_batch_find(m, bad_utf8, 2));
  assert(!matcher_batch_find(m, texts, 0));
  assert(!matcher_find_any(m, "", &id));
  assert(!matcher_find(m, "cat", NULL));
  assert(!matcher_is_match(NULL, "cat"));
  assert(!matcher_new(invalid_utf8));
  matcher_free(m);

  b = matcher_builder_new();
  assert(b && matcher_builder_add_rule(b, 5, TRANSFORM_NONE, "a"));
  assert(matcher_builder_add_rule(b, 5, TRANSFORM_DELETE, "b"));
  assert(!matcher_builder_build(b));
  assert(!matcher_new("{\"1\":{\"5\":\"a\"},\"4\":{\"5\":\"b\"}}"));
  m = matcher_new("{\"1\":{\"4294967295\":\"cat\"}}");
  assert(m && matcher_is_match(m, "cat"));
  matcher_free(m);
  // JSON can represent embedded NUL bytes in expressions.
  m = matcher_new("{\"1\":{\"7\":\"a\\u0000b\"}}");
  assert(m);
  rule = matcher_rule(m, 7);
  assert(rule && rule->expression_len == 3);
  assert(rule->expression[0] == 'a' && rule->expression[1] == 0 &&
         rule->expression[2] == 'b' && rule->expression[3] == 0);
  matcher_free(m);
  // Rule copies remain valid after the matcher is freed.
  assert(rule->id == 7 && rule->expression[2] == 'b');
  matcher_rule_free(rule);
  assert(!matcher_new("invalid"));
  assert(!matcher_new("{\"1\":{\"1\":\"\"}}"));
  assert(!matcher_builder_add_rule(NULL, 0, TRANSFORM_NONE, "x"));
  assert(!matcher_builder_build(NULL));
  assert(!matcher_heap_bytes(NULL));
  b = matcher_builder_new();
  assert(b);
  assert(!matcher_builder_add_rule(b, 0, 0, "x"));
  assert(!matcher_builder_add_rule(b, 0, 1024, "x"));
  assert(!matcher_builder_add_rule(b, 0, 1025, "x"));
  assert(!matcher_builder_add_rule(b, 0, TRANSFORM_NONE, invalid_utf8));
  assert(!matcher_builder_add_rule(b, 0, TRANSFORM_NONE, NULL));
  assert(matcher_builder_add_rule(b, 9, TRANSFORM_NONE | TRANSFORM_DELETE, "ab"));
  m = matcher_builder_build(b);
  assert(m && matcher_is_match(m, "a-b"));
  rule = matcher_rule(m, 9);
  assert(rule && rule->transform == TRANSFORM_DELETE);
  matcher_rule_free(rule);
  matcher_free(m);
  assert(!matcher_new("{\"0\":{\"1\":\"x\"}}"));
  assert(!matcher_new("{\"1024\":{\"1\":\"x\"}}"));
  const Transform transforms[] = {TRANSFORM_DIACRITIC, TRANSFORM_CONFUSABLE, TRANSFORM_NUMBER};
  const char *expressions[] = {"cafe", "a", "1"};
  const char *transform_texts[] = {"café", "а", "一"};
  for (size_t i = 0; i < 3; ++i) {
    b = matcher_builder_new();
    assert(b && matcher_builder_add_rule(b, 1, transforms[i], expressions[i]));
    m = matcher_builder_build(b);
    assert(m && matcher_is_match(m, transform_texts[i]));
    rule = matcher_rule(m, 1);
    assert(rule && rule->transform == transforms[i]);
    matcher_rule_free(rule);
    matcher_free(m);
  }
  matcher_free(NULL);
  matcher_builder_free(NULL);
  return 0;
}
