package com.matcherjava.extensiontypes;

import java.io.Serializable;

/** A rule and its transform bit mask. IDs are unsigned 32-bit values. */
public record Rule(long id, String expression, int transform) implements Serializable {}
