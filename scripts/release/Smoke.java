import com.matcherjava.MatcherBuilder;
import com.matcherjava.extensiontypes.Transform;

class Smoke {
  public static void main(String[] args) {
    try (var matcher = new MatcherBuilder().addLiteral(1, Transform.NORMALIZE, "abc").build()) {
      var hit = matcher.find("中ＡＢＣ").orElseThrow();
      if (hit.id() != 1 || hit.start() != 3 || hit.end() != 12 || matcher.isMatch("xyz")) {
        throw new AssertionError(hit);
      }
    }
  }
}
