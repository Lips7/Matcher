package com.matcherjava;

import static org.junit.Assert.*;

import com.matcherjava.extensiontypes.Match;
import com.matcherjava.extensiontypes.Transform;
import com.matcherjava.extensiontypes.RuleKind;
import java.io.ByteArrayInputStream;
import java.io.ByteArrayOutputStream;
import java.io.ObjectInputStream;
import java.io.ObjectOutputStream;
import org.junit.Test;

public class TestMatcher {
  @Test
  public void builderRemainsUsableAfterInvalidAddsAndBuilds() {
    MatcherBuilder builder = new MatcherBuilder().addLiteral(1, Transform.NONE, "猫");
    assertThrowsInvalid(() -> builder.addExpression(2, Transform.NONE, "\uD800"));
    assertThrowsInvalid(() -> builder.addExpression(2, -1, "bad"));
    builder.addExpression(1, Transform.NONE, "duplicate");
    try (Matcher first = builder.build()) {
      assertTrue(first.isMatch("猫"));
      assertFalse(first.isMatch("duplicate"));
      try {
        builder.build();
        fail("Empty builder accepted");
      } catch (IllegalArgumentException expected) {
        // Builder was cleared.
      }
      builder.addExpression(2, Transform.NONE, "dog");
      try (Matcher second = builder.build()) {
        assertTrue(first.isMatch("猫"));
        assertFalse(first.isMatch("dog"));
        assertTrue(second.isMatch("dog"));
        assertFalse(second.isMatch("猫"));
      }
    }
  }

  @Test
  public void ruleFallbackAndGeneratedBoundaries() {
    int mask = Transform.ROMANIZE | Transform.EMOJI;
    try (Matcher m = new MatcherBuilder()
        .addExpression(1, Transform.NONE, "a|b~a~b")
        .addLiteral(1, mask, "西安")
        .addExpression(2, Transform.NONE, "x{0,4294967295}&x{1}")
        .addLiteral(2, mask, " fire ")
        .build()) {
      assertEquals(new Match(1, 1, 10), m.find("!西\u200d安").orElseThrow());
      assertTrue(java.util.Arrays.equals(new boolean[] {true, true, false, true},
          m.batchIsMatch(new String[] {"西\ufe0f安", "xi an", "🔥", " 🔥 "})));
      assertEquals(" fire ", m.rule(2).orElseThrow().text());
    }
  }

  @Test
  public void packedKindWireTags() {
    var bytes = new ByteArrayOutputStream();
    Codec.writeRule(bytes, 1, Transform.NONE, RuleKind.EXPRESSION, "a&b");
    Codec.writeRule(bytes, 2, Transform.NONE, RuleKind.LITERAL, "a&b");
    assertArrayEquals(new byte[] {
        0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 3, 'a', '&', 'b',
        0, 0, 0, 2, 0, 0, 1, 0, 0, 0, 3, 'a', '&', 'b'
    }, bytes.toByteArray());
  }

  @Test
  public void packedKindsRoundTripThroughRust() {
    try (Matcher m = new MatcherBuilder()
        .addLiteral(1, Transform.NONE, "a&b")
        .addExpression(2, Transform.NONE, "a&b")
        .build()) {
      assertEquals(RuleKind.LITERAL, m.rule(1).orElseThrow().kind());
      assertEquals(RuleKind.EXPRESSION, m.rule(2).orElseThrow().kind());
      assertArrayEquals(new long[] {2}, m.matchIds("a b"));
    }
  }

  @Test
  public void stableMasksAndComposition() {
    assertEquals(5, Transform.NORMALIZE | Transform.VARIANT);
    assertEquals(264, Transform.EMOJI | Transform.DIACRITIC);
    try (Matcher m = new MatcherBuilder()
        .addExpression(1, Transform.NONE, "!~\\b!")
        .addLiteral(1, Transform.VARIANT | Transform.NORMALIZE, "车")
        .addExpression(2, Transform.NONE, "a{2}&a|b{0,1}")
        .addLiteral(2, Transform.EMOJI | Transform.DIACRITIC, "pinata")
        .addExpression(3, Transform.NONE, "a|b{3}&a{0,1}&b{0,1}")
        .addLiteral(3, Transform.NORMALIZE | Transform.DIGIT, "⑴")
        .build()) {
      assertEquals(new Match(1, 0, 3), m.find("\uF902").orElseThrow());
      assertEquals(new Match(2, 0, 4), m.find("🪅").orElseThrow());
      assertEquals(new Match(3, 0, 1), m.find("1").orElseThrow());
    }
  }

  @Test
  public void explicitJson() {
    byte[] json = """
        [{"id":42,"transform":0,"literal":"猫"}]
        """.getBytes(java.nio.charset.StandardCharsets.UTF_8);
    try (Matcher matcher = new Matcher(json)) {
      assertEquals(42, matcher.findAny("猫").orElseThrow());
    }
  }

  @Test
  public void literalRules() {
    try (Matcher matcher = new MatcherBuilder()
        .addLiteral(1, Transform.NONE, "AT&T")
        .addLiteral(2, Transform.NONE, "\\bword\\b")
        .addLiteral(3, Transform.NONE, "plain")
        .build()) {
      assertTrue(matcher.isMatch("AT&T"));
      assertTrue(matcher.isMatch("\\bword\\b"));
      assertFalse(matcher.isMatch("AT"));
      assertFalse(matcher.isMatch("word"));
      assertEquals("AT&T", matcher.rule(1).orElseThrow().text());
      assertEquals(RuleKind.LITERAL, matcher.rule(1).orElseThrow().kind());
      assertEquals("plain", matcher.rule(3).orElseThrow().text());
    }
  }

  @Test
  public void builderAndJsonAgree() {
    byte[] json = """
        [{"id":7,"transform":0,"expression":"cat|dog"},
         {"id":8,"transform":0,"literal":"a&b"},
         {"id":9,"transform":0,"literal":"|=x"}]
        """.getBytes(java.nio.charset.StandardCharsets.UTF_8);
    try (Matcher built = new MatcherBuilder()
        .addExpression(7, Transform.NONE, "cat|dog")
        .addLiteral(8, Transform.NONE, "a&b")
        .addLiteral(9, Transform.NONE, "|=x")
        .build();
        Matcher parsed = new Matcher(json)) {
      for (String text : new String[] {"cat", "dog", "a&b", "a b", "|=x", "x", ""}) {
        assertEquals(parsed.isMatch(text), built.isMatch(text));
      }
      for (long id : new long[] {7, 8, 9}) {
        assertEquals(parsed.rule(id), built.rule(id));
      }
    }
  }

  @Test
  public void countsAndUnicodeBoundaries() {
    try (Matcher matcher = new MatcherBuilder()
        .addExpression(1, Transform.NONE, "a&a")
        .addExpression(2, Transform.NONE, "a{2,}")
        .addExpression(3, Transform.NONE, "a{2}")
        .addExpression(4, Transform.NONE, "b&a{0,2}")
        .addExpression(5, Transform.NONE, "\\b猫\\b")
        .build()) {
      assertTrue(java.util.Arrays.stream(matcher.matchIds("a")).anyMatch(id -> id == 1));
      assertFalse(java.util.Arrays.stream(matcher.matchIds("a")).anyMatch(id -> id == 2 || id == 3));
      assertTrue(java.util.Arrays.stream(matcher.matchIds("aa")).anyMatch(id -> id == 2));
      assertTrue(java.util.Arrays.stream(matcher.matchIds("aa")).anyMatch(id -> id == 3));
      assertTrue(java.util.Arrays.stream(matcher.matchIds("b")).anyMatch(id -> id == 4));
      assertTrue(java.util.Arrays.stream(matcher.matchIds(" 猫 ")).anyMatch(id -> id == 5));
      assertFalse(java.util.Arrays.stream(matcher.matchIds("小猫")).anyMatch(id -> id == 5));
    }
  }

  @Test
  public void rejectsMalformedPackedRules() {
    for (byte[] bytes : new byte[][] {
        {}, {0}, new byte[11],
        {0, 0, 0, 1, 0, 1, 2, 0, 0, 0, 0},
        {0, 0, 0, 1, 0, 1, 0, 0, 0, 0, 2, 65},
        {0, 0, 0, 1, 0, 1, 0, 0, 0, 0, 1, (byte) 0xff}
    }) {
      try {
        long pointer = MatcherJava.createRules(bytes);
        if (pointer != 0) MatcherJava.destroy(pointer);
        fail("Invalid packed rules accepted");
      } catch (RuntimeException expected) {
        // Expected.
      }
    }
  }

  @Test
  public void extendedTransforms() {
    int[] transforms = {Transform.DIACRITIC, Transform.CONFUSABLE, Transform.DIGIT};
    String[] expressions = {"cafe", "a", "1"};
    String[] texts = {"café", "а", "一"};
    for (int i = 0; i < transforms.length; i++) {
      try (Matcher matcher = new MatcherBuilder().addExpression(1, transforms[i], expressions[i]).build()) {
        assertTrue(matcher.isMatch(texts[i]));
        assertEquals(transforms[i], matcher.rule(1).orElseThrow().transform());
      }
    }
  }

  @Test
  public void queriesAndUnsignedIds() {
    long high = 0xffff_ffffL;
    try (Matcher matcher = new MatcherBuilder()
        .addExpression(high, Transform.DELETE, "ab")
        .addExpression(0, Transform.NONE, "cat|dog")
        .build()) {
      assertTrue(matcher.isMatch("中a-b"));
      assertEquals(high, matcher.findAny("中a-b").orElseThrow());
      assertArrayEquals(new long[] {high}, matcher.matchIds("中a-b"));
      assertEquals(new Match(high, 3, 6), matcher.find("中a-b").orElseThrow());
      assertEquals(1, matcher.findAll("中a-b").length);
      assertEquals("ab", matcher.rule(high).orElseThrow().text());
      assertTrue(matcher.rule(42).isEmpty());
      assertTrue(matcher.find("nothing").isEmpty());
      String[] texts = {"中a-b", "dog", ""};
      assertTrue(java.util.Arrays.equals(new boolean[] {true, true, false}, matcher.batchIsMatch(texts)));
      assertArrayEquals(new long[] {high, 0, -1}, matcher.batchFindAny(texts));
      assertArrayEquals(new long[] {high}, matcher.batchMatchIds(texts)[0]);
      assertEquals(new Match(high, 3, 6), matcher.batchFind(texts)[0]);
      assertNull(matcher.batchFind(texts)[2]);
      assertEquals(0, matcher.batchFindAll(texts)[2].length);
      assertEquals(0, matcher.batchFindAll(new String[0]).length);
    }
  }

  @Test
  public void skipsInvalidRulesAndDuplicateIds() {
    try (Matcher matcher = new MatcherBuilder()
        .addExpression(1, Transform.NONE, "a&&b")
        .addLiteral(1, Transform.NONE, "first")
        .addLiteral(1, Transform.NONE, "second")
        .addLiteral(2, 512, "invalid")
        .addLiteral(3, Transform.ROMANIZE | Transform.ROMANIZE_COMPACT, "conflict")
        .build()) {
      assertTrue(matcher.isMatch("first"));
      assertFalse(matcher.isMatch("second"));
      assertFalse(matcher.isMatch("invalid"));
      assertFalse(matcher.isMatch("conflict"));
    }
  }

  @Test(expected = IllegalArgumentException.class)
  public void allInvalidRules() {
    new MatcherBuilder().addLiteral(1, 512, "invalid").build();
  }

  @Test(expected = IllegalArgumentException.class)
  public void outOfRangeId() {
    new MatcherBuilder().addExpression(0x1_0000_0000L, Transform.NONE, "a");
  }

  @Test
  public void serializedMatcher() throws Exception {
    byte[] bytes;
    try (Matcher matcher = new MatcherBuilder().addExpression(1, Transform.NONE, "a&b")
        .addExpression(2, Transform.DIGIT, "1").build()) {
      ByteArrayOutputStream buffer = new ByteArrayOutputStream();
      try (ObjectOutputStream out = new ObjectOutputStream(buffer)) {
        out.writeObject(matcher);
      }
      bytes = buffer.toByteArray();
    }
    try (ObjectInputStream in = new ObjectInputStream(new ByteArrayInputStream(bytes));
        Matcher matcher = (Matcher) in.readObject()) {
      assertTrue(matcher.isMatch("a b"));
      assertTrue(matcher.isMatch("一"));
      assertEquals(Transform.DIGIT, matcher.rule(2).orElseThrow().transform());
    }
  }

  @Test(expected = IllegalStateException.class)
  public void closedMatcher() {
    Matcher matcher = new MatcherBuilder().addExpression(1, Transform.NONE, "a").build();
    matcher.close();
    matcher.close();
    matcher.isMatch("a");
  }

  @Test(expected = java.io.NotSerializableException.class)
  public void cannotSerializeClosedMatcher() throws Exception {
    Matcher matcher = new MatcherBuilder().addExpression(1, Transform.NONE, "a").build();
    matcher.close();
    try (ObjectOutputStream out = new ObjectOutputStream(new ByteArrayOutputStream())) {
      out.writeObject(matcher);
    }
  }
  @Test(expected = IllegalArgumentException.class)
  public void emptyBuilder() {
    new MatcherBuilder().build();
  }

  @Test(expected = NullPointerException.class)
  public void nullConfig() {
    new Matcher(null);
  }

  @Test(expected = IllegalArgumentException.class)
  public void invalidJson() {
    new Matcher(new byte[] {'{'});
  }

  @Test
  public void duplicateJsonIds() {
    try (Matcher matcher = new Matcher("[{\"id\":4,\"transform\":0,\"literal\":\"a\"},{\"id\":4,\"transform\":2,\"literal\":\"b\"}]"
        .getBytes(java.nio.charset.StandardCharsets.UTF_8))) {
      assertEquals("a", matcher.rule(4).orElseThrow().text());
    }
  }

  @Test
  public void unicodeAndBatchConsistency() throws Exception {
    try (Matcher matcher = new MatcherBuilder()
        .addExpression(1, Transform.NONE, "猫")
        .addExpression(2, Transform.VARIANT, "测试")
        .addExpression(3, Transform.NONE, "a\\b\"c")
        .build()) {
      assertTrue(matcher.isMatch("測試"));
      assertEquals("a\\b\"c", matcher.rule(3).orElseThrow().text());
      String[] texts = new String[4097];
      for (int i = 0; i < texts.length; i++) {
        texts[i] = i % 2 == 0 ? "前\0猫😀" : "";
      }
      boolean[] flags = matcher.batchIsMatch(texts);
      long[][] ids = matcher.batchMatchIds(texts);
      Match[][] hits = matcher.batchFindAll(texts);
      Match[] first = matcher.batchFind(texts);
      for (int i = 0; i < texts.length; i++) {
        assertEquals(matcher.isMatch(texts[i]), flags[i]);
        assertArrayEquals(matcher.matchIds(texts[i]), ids[i]);
        assertArrayEquals(matcher.findAll(texts[i]), hits[i]);
        assertEquals(matcher.find(texts[i]).orElse(null), first[i]);
      }
      assertEquals(new Match(1, 4, 7), first[0]);
      String[] large = {"x".repeat(1_048_577) + "猫", "", "猫"};
      assertTrue(matcher.batchIsMatch(large)[0]);
      assertArrayEquals(new long[] {1, -1, 1}, matcher.batchFindAny(large));
      assertArrayEquals(matcher.matchIds(large[0]), matcher.batchMatchIds(large)[0]);
      assertEquals(matcher.find(large[0]).orElseThrow(), matcher.batchFind(large)[0]);
      assertArrayEquals(matcher.findAll(large[0]), matcher.batchFindAll(large)[0]);
      var pool = java.util.concurrent.Executors.newFixedThreadPool(4);
      try {
        var tasks = new java.util.ArrayList<java.util.concurrent.Future<Boolean>>();
        for (int i = 0; i < 32; i++) {
          tasks.add(pool.submit(() -> matcher.isMatch("猫")));
        }
        for (var task : tasks) {
          assertTrue(task.get());
        }
      } finally {
        pool.shutdown();
      }
    }
  }
  @Test
  public void rejectsUnpairedSurrogatesAndInvalidBits() {
    for (String invalid : new String[] {"\uD800", "\uDC00", "a\uD800b"}) {
      assertThrowsInvalid(() -> new MatcherBuilder().addExpression(1, Transform.NONE, invalid));
      try (Matcher matcher = new MatcherBuilder().addExpression(1, Transform.NONE, "😀").build()) {
        assertThrowsInvalid(() -> matcher.isMatch(invalid));
        assertThrowsInvalid(() -> matcher.batchFind(new String[] {invalid}));
        assertTrue(matcher.isMatch("😀"));
        assertEquals("😀", matcher.rule(1).orElseThrow().text());
      }
    }
    for (int bits : new int[] {-1, 65536}) {
      assertThrowsInvalid(() -> new MatcherBuilder().addExpression(1, bits, "a"));
    }
  }

  private static void assertThrowsInvalid(Runnable action) {
    try {
      action.run();
      fail("Invalid input accepted");
    } catch (IllegalArgumentException expected) {
      // Expected.
    }
  }

  @Test
  public void malformedPackedInput() {
    long pointer = MatcherJava.create("[{\"id\":1,\"transform\":0,\"literal\":\"猫\"}]".getBytes(java.nio.charset.StandardCharsets.UTF_8));
    try {
      for (byte[] bytes : new byte[][] {
          {0, 0}, {0, 0, 0, 2, 1}, {0, 0, 0, 1, (byte) 0xff}
      }) {
        try {
          MatcherJava.batchIsMatchPacked(pointer, bytes);
          fail("Invalid packed input accepted");
        } catch (RuntimeException expected) {
          // Invalid framing and UTF-8 are reported through JNI.
        }
      }
    } finally {
      MatcherJava.destroy(pointer);
    }
  }
}
