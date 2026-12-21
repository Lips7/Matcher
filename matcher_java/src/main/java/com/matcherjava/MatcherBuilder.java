package com.matcherjava;

import com.matcherjava.extensiontypes.Transform;
import java.io.ByteArrayOutputStream;
import java.nio.charset.StandardCharsets;
import java.util.LinkedHashMap;
import java.util.Map;
import java.util.Objects;

/** Builds a matcher from rules with globally unique unsigned 32-bit IDs. */
public final class MatcherBuilder {
  private record Entry(int transform, String expression, boolean literal) {}

  private final Map<Long, Entry> rules = new LinkedHashMap<>();

  /** Adds a rule using a named transform. */
  public MatcherBuilder addRule(long id, Transform transform, String expression) {
    return addRule(id, Objects.requireNonNull(transform, "transform").getValue(), expression);
  }

  /** Adds a rule using a transform bit mask. */
  public MatcherBuilder addRule(long id, int transform, String expression) {
    return add(id, transform, expression, false);
  }

  private MatcherBuilder add(long id, int transform, String expression, boolean literal) {
    Matcher.checkId(id);
    Transform.checkBits(transform);
    Utf8.checked(expression);
    if (rules.putIfAbsent(id, new Entry(transform, expression, literal)) != null) {
      throw new IllegalArgumentException("Duplicate rule ID: " + id);
    }
    return this;
  }

  /** Adds literal text without interpreting rule syntax. */
  public MatcherBuilder addLiteral(long id, Transform transform, String literal) {
    return addLiteral(id, Objects.requireNonNull(transform, "transform").getValue(), literal);
  }

  /** Adds literal text using a transform bit mask. */
  public MatcherBuilder addLiteral(long id, int transform, String literal) {
    return add(id, transform, literal, true);
  }

  /** Compiles the accumulated rules. */
  public Matcher build() {
    if (rules.isEmpty()) {
      throw new IllegalStateException("No rules added to builder");
    }
    return new Matcher(MatcherJava.createRules(packRules()));
  }

  // Each rule contains a big-endian ID, transform, literal flag and UTF-8 length.
  private byte[] packRules() {
    var out = new ByteArrayOutputStream();
    rules.forEach((id, entry) -> {
      writeInt(out, id.intValue());
      out.write(entry.transform() >>> 8);
      out.write(entry.transform());
      out.write(entry.literal() ? 1 : 0);
      byte[] text = entry.expression().getBytes(StandardCharsets.UTF_8);
      writeInt(out, text.length);
      out.writeBytes(text);
    });
    return out.toByteArray();
  }

  private static void writeInt(ByteArrayOutputStream out, int value) {
    out.write(value >>> 24);
    out.write(value >>> 16);
    out.write(value >>> 8);
    out.write(value);
  }
}
