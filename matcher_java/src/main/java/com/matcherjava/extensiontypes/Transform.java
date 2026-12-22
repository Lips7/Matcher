package com.matcherjava.extensiontypes;

/** Bit flags controlling text transformation. Combine flags with bitwise OR. */
public final class Transform {
  private Transform() {}

  public static final int NONE = 0;
  public static final int VARIANT = 1;
  public static final int DELETE = 2;
  public static final int NORMALIZE = 4;
  public static final int DIACRITIC = 8;
  public static final int CONFUSABLE = 16;
  public static final int DIGIT = 32;
  public static final int ROMANIZE = 64;
  public static final int ROMANIZE_COMPACT = 128;
  public static final int EMOJI = 256;

  private static final int VALID_BITS = (EMOJI << 1) - 1;
  private static final int ROMANIZATION = ROMANIZE | ROMANIZE_COMPACT;

  /** Reject unknown bits and conflicting romanization modes. */
  public static void checkBits(int bits) {
    if ((bits & ~VALID_BITS) != 0 || (bits & ROMANIZATION) == ROMANIZATION) {
      throw new IllegalArgumentException("Invalid transform bits: " + bits);
    }
  }
}
