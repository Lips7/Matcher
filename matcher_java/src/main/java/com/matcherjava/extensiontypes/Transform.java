package com.matcherjava.extensiontypes;

/**
 * Enumeration representing the different types of processing that can be
 * applied during matching.
 */
public enum Transform {
  NONE(0b00000001),
  VARIANT_NORM(0b00000010),
  DELETE(0b00000100),
  NORMALIZE(0b00001000),
  DELETE_NORMALIZE(0b00001100),
  VARIANT_NORM_DELETE_NORMALIZE(0b00001110),
  ROMANIZE(0b00010000),
  ROMANIZE_CHAR(0b00100000),
  EMOJI_NORM(64),
  DIACRITIC(128),
  CONFUSABLE(256),
  NUMBER(512);

  private final int value;

  Transform(int value) {
    this.value = value;
  }

  /** Rejects empty masks and bits unsupported by the native engine. */
  public static void checkBits(int bits) {
    int valid = NONE.value | VARIANT_NORM.value | DELETE.value | NORMALIZE.value
        | ROMANIZE.value | ROMANIZE_CHAR.value | EMOJI_NORM.value
        | DIACRITIC.value | CONFUSABLE.value | NUMBER.value;
    if (bits == 0 || (bits & ~valid) != 0) {
      throw new IllegalArgumentException("Invalid transform bits: " + bits);
    }
  }

  public int getValue() {
    return value;
  }

  /** Combine two transforms with bitwise OR. */
  public static int or(Transform first, Transform second) {
    return first.value | second.value;
  }

  /** Intersect two transforms with bitwise AND. */
  public static int and(Transform first, Transform second) {
    return first.value & second.value;
  }

  /** Combine any number of transforms with bitwise OR. */
  public static int combine(Transform... types) {
    int result = 0;
    for (Transform pt : types) {
      result |= pt.value;
    }
    return result;
  }

  @Override
  public String toString() {
    return String.valueOf(value);
  }
}
