package com.matcherjava.extensiontypes;

import java.io.Serializable;

/** A rule with an unsigned 32-bit ID and transform bit mask. */
public record Rule(long id, int transform, RuleKind kind, String text) implements Serializable {
  private Rule(long id, int transform, boolean literal, String text) {
    this(id, transform, literal ? RuleKind.LITERAL : RuleKind.EXPRESSION, text);
  }
}
