package com.matcherjava;

import static org.junit.Assert.*;

import com.matcherjava.extensiontypes.Match;
import java.io.ByteArrayInputStream;
import java.io.ByteArrayOutputStream;
import java.io.ObjectInputStream;
import java.io.ObjectOutputStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.Comparator;
import org.junit.Test;

public class TestContract {
  private static Matcher restore(Matcher matcher) throws Exception {
    var bytes = new ByteArrayOutputStream();
    try (var output = new ObjectOutputStream(bytes)) {
      output.writeObject(matcher);
    }
    try (var input = new ObjectInputStream(new ByteArrayInputStream(bytes.toByteArray()))) {
      return (Matcher) input.readObject();
    }
  }

  @Test
  public void sharedContract() throws Exception {
    var path = Path.of("../matcher_rs/tests/fixtures/contracts.tsv");
    for (String row : Files.readAllLines(path)) {
      if (row.startsWith("#")) continue;
      String[] fields = row.split("\\t", -1);
      String text = fields[1];
      byte[] rules = fields[3].getBytes(StandardCharsets.UTF_8);
      if (fields[2].equals("error")) {
        try (Matcher ignored = new Matcher(rules)) {
          fail(fields[0]);
        } catch (IllegalArgumentException expected) {
          continue;
        }
      }
      try (Matcher original = new Matcher(rules); Matcher restored = restore(original)) {
        for (Matcher m : new Matcher[] {original, restored}) {
          Match[] hits = m.findAll(text);
          Arrays.sort(hits, Comparator.comparingLong(Match::start)
              .thenComparingLong(Match::end).thenComparingLong(Match::id));
          String proof = Arrays.stream(hits)
              .map(h -> h.id() + ":" + h.start() + ":" + h.end())
              .collect(java.util.stream.Collectors.joining(","));
          assertEquals(fields[0], fields[2], hits.length == 0 ? "-" : proof);
          assertEquals(hits.length == 0 ? null : hits[0], m.find(text).orElse(null));
          assertEquals(m.find(text).orElse(null), m.batchFind(new String[] {text})[0]);
          assertEquals(hits.length != 0, m.isMatch(text));
          long[] ids = Arrays.stream(hits).mapToLong(Match::id).sorted().toArray();
          assertArrayEquals(ids, Arrays.stream(m.matchIds(text)).sorted().toArray());
          var any = m.findAny(text);
          assertEquals(ids.length != 0, any.isPresent());
          if (any.isPresent()) assertTrue(Arrays.binarySearch(ids, any.getAsLong()) >= 0);
        }
      }
    }
  }
}
