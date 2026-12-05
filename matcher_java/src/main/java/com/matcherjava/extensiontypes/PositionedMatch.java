package com.matcherjava.extensiontypes;

import java.io.Serializable;

/** A rule and its half-open UTF-8 byte range in the original input. */
public record PositionedMatch(SimpleResult result, long start, long end)
    implements Serializable {
  private static final long serialVersionUID = 1L;
}
