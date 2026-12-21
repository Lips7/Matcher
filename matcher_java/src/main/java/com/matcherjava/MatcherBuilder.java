package com.matcherjava;

import com.matcherjava.extensiontypes.Transform;
import java.io.ByteArrayOutputStream;
import java.util.Objects;

/** Builds a matcher from rules with globally unique unsigned 32-bit IDs. */
public final class MatcherBuilder {
  private ByteArrayOutputStream rules = new ByteArrayOutputStream();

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
    final byte[] text = Utf8.encode(expression);
    writeInt(rules, (int) id);
    rules.write(transform >>> 8);
    rules.write(transform);
    rules.write(literal ? 1 : 0);
    writeInt(rules, text.length);
    rules.writeBytes(text);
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

  /** Compiles and clears the accumulated rules, even if compilation fails. */
  public Matcher build() {
    if (rules.size() == 0) {
      throw new IllegalStateException("No rules added to builder");
    }
    byte[] packed = rules.toByteArray();
    rules = new ByteArrayOutputStream();
    return new Matcher(MatcherJava.createRules(packed));
  }

  private static void writeInt(ByteArrayOutputStream out, int value) {
    out.write(value >>> 24);
    out.write(value >>> 16);
    out.write(value >>> 8);
    out.write(value);
  }
}
