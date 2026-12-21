package com.matcherjava.extensiontypes;

import java.io.Serializable;

/** Rule ID and half-open UTF-8 byte offsets in the original input. */
public record Match(long id, long start, long end) implements Serializable {}
