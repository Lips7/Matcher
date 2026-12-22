package com.matcherjava;

import com.matcherjava.extensiontypes.Match;
import com.matcherjava.extensiontypes.RuleKind;
import java.io.ByteArrayOutputStream;
import java.nio.charset.StandardCharsets;
import java.util.Objects;

final class Codec {
  private Codec() {}

  private static String checked(String text) {
    Objects.requireNonNull(text, "text");
    for (int i = 0; i < text.length(); i++) {
      char c = text.charAt(i);
      if (Character.isSurrogate(c)) {
        if (!Character.isHighSurrogate(c) || ++i == text.length()
            || !Character.isLowSurrogate(text.charAt(i))) {
          throw new IllegalArgumentException("Unpaired UTF-16 surrogate");
        }
      }
    }
    return text;
  }

  static byte[] encode(String text) {
    return checked(text).getBytes(StandardCharsets.UTF_8);
  }

  static void checkId(long id) {
    if (id < 0 || id > 0xffff_ffffL) {
      throw new IllegalArgumentException("Rule ID must be an unsigned 32-bit integer");
    }
  }

  static byte[][] bytes(String[] texts) {
    byte[][] result = new byte[texts.length][];
    for (int i = 0; i < texts.length; i++) {
      result[i] = encode(texts[i]);
    }
    return result;
  }

  // Keep the additional packed allocation bounded. Larger batches use byte[][].
  static byte[] packTexts(byte[][] texts) {
    long size = 0;
    for (byte[] text : texts) {
      size += 4L + text.length;
      if (size > 1_048_576) {
        return null;
      }
    }
    byte[] packed = new byte[(int) size];
    int offset = 0;
    for (byte[] text : texts) {
      int length = text.length;
      packed[offset++] = (byte) (length >>> 24);
      packed[offset++] = (byte) (length >>> 16);
      packed[offset++] = (byte) (length >>> 8);
      packed[offset++] = (byte) length;
      System.arraycopy(text, 0, packed, offset, length);
      offset += length;
    }
    return packed;
  }

  static Match matchAt(long[] values, int i) {
    return new Match(values[i], values[i + 1], values[i + 2]);
  }

  static Match[] matches(long[] values) {
    Match[] result = new Match[values.length / 3];
    for (int i = 0; i < result.length; i++) {
      result[i] = matchAt(values, i * 3);
    }
    return result;
  }

  static Match[] firstMatches(long[][] rows) {
    Match[] result = new Match[rows.length];
    for (int i = 0; i < rows.length; i++) {
      if (rows[i].length != 0) {
        result[i] = matchAt(rows[i], 0);
      }
    }
    return result;
  }

  static Match[][] allMatches(long[][] rows) {
    Match[][] result = new Match[rows.length][];
    for (int i = 0; i < rows.length; i++) {
      result[i] = matches(rows[i]);
    }
    return result;
  }

  static void writeRule(ByteArrayOutputStream rules, long id, int transform,
      RuleKind kind, String text) {
    checkId(id);
    if (transform < 0 || transform > 0xffff) {
      throw new IllegalArgumentException("Transform must fit in an unsigned 16-bit integer");
    }
    final byte[] encoded = encode(text);
    writeInt(rules, (int) id);
    rules.write(transform >>> 8);
    rules.write(transform);
    int tag = switch (kind) {
      case EXPRESSION -> 0;
      case LITERAL -> 1;
    };
    rules.write(tag);
    writeInt(rules, encoded.length);
    rules.writeBytes(encoded);
  }

  private static void writeInt(ByteArrayOutputStream out, int value) {
    out.write(value >>> 24);
    out.write(value >>> 16);
    out.write(value >>> 8);
    out.write(value);
  }
}
