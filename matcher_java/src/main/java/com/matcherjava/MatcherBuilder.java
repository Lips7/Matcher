package com.matcherjava;

import com.matcherjava.extensiontypes.RuleKind;
import java.io.ByteArrayOutputStream;

/** Builds a matcher from rules with globally unique unsigned 32-bit IDs. */
public final class MatcherBuilder {
  private ByteArrayOutputStream rules = new ByteArrayOutputStream();

  /** Adds a rule expression using a transform bit mask. */
  public MatcherBuilder addExpression(long id, int transform, String expression) {
    Codec.writeRule(rules, id, transform, RuleKind.EXPRESSION, expression);
    return this;
  }

  /** Adds literal text without interpreting rule syntax. */
  public MatcherBuilder addLiteral(long id, int transform, String literal) {
    Codec.writeRule(rules, id, transform, RuleKind.LITERAL, literal);
    return this;
  }

  /** Compiles and clears the accumulated rules, even if compilation fails. */
  public Matcher build() {
    byte[] packed = rules.toByteArray();
    rules = new ByteArrayOutputStream();
    return new Matcher(MatcherJava.createRules(packed));
  }
}
