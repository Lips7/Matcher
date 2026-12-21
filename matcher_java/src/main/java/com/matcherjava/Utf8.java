package com.matcherjava;

import java.nio.charset.StandardCharsets;
import java.util.Objects;

final class Utf8 {
  private Utf8() {}

  static String checked(String text) {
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
}
