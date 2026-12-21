package com.matcherjava;

import com.matcherjava.extensiontypes.Transform;
import java.nio.charset.StandardCharsets;
import java.util.LinkedHashMap;
import java.util.Map;
import java.util.Objects;

/** Builds a matcher from rules with globally unique unsigned 32-bit IDs. */
public final class MatcherBuilder {
  private record Entry(int transform, String expression) {}

  private final Map<Long, Entry> rules = new LinkedHashMap<>();

  /** Adds a rule using a named transform. */
  public MatcherBuilder addRule(long id, Transform transform, String expression) {
    return addRule(id, Objects.requireNonNull(transform, "transform").getValue(), expression);
  }

  /** Adds a rule using a transform bit mask. */
  public MatcherBuilder addRule(long id, int transform, String expression) {
    Matcher.checkId(id);
    Transform.checkBits(transform);
    Utf8.checked(expression);
    if (rules.putIfAbsent(id, new Entry(transform, expression)) != null) {
      throw new IllegalArgumentException("Duplicate rule ID: " + id);
    }
    return this;
  }

  /** Compiles the accumulated rules. */
  public Matcher build() {
    if (rules.isEmpty()) {
      throw new IllegalStateException("No rules added to builder");
    }
    return new Matcher(toJsonBytes());
  }

  byte[] toJsonBytes() {
    Map<Integer, Map<Long, String>> table = new LinkedHashMap<>();
    rules.forEach((id, entry) -> table
        .computeIfAbsent(entry.transform(), k -> new LinkedHashMap<>())
        .put(id, entry.expression()));
    StringBuilder sb = new StringBuilder("{");
    boolean firstOuter = true;
    for (var outer : table.entrySet()) {
      if (!firstOuter) {
        sb.append(',');
      }
      firstOuter = false;
      sb.append('"').append(outer.getKey()).append("\":{");
      boolean firstInner = true;
      for (var inner : outer.getValue().entrySet()) {
        if (!firstInner) {
          sb.append(',');
        }
        firstInner = false;
        sb.append('"').append(inner.getKey()).append("\":\"");
        escapeJson(sb, inner.getValue());
        sb.append('"');
      }
      sb.append('}');
    }
    return sb.append('}').toString().getBytes(StandardCharsets.UTF_8);
  }

  private static void escapeJson(StringBuilder sb, String s) {
    for (int i = 0; i < s.length(); i++) {
      char c = s.charAt(i);
      switch (c) {
        case '"' -> sb.append("\\\"");
        case '\\' -> sb.append("\\\\");
        case '\n' -> sb.append("\\n");
        case '\r' -> sb.append("\\r");
        case '\t' -> sb.append("\\t");
        default -> {
          if (c < 0x20) {
            sb.append(String.format("\\u%04x", (int) c));
          } else {
            sb.append(c);
          }
        }
      }
    }
  }
}
