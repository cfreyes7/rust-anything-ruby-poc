# Fuzz diferencial propio: original Ruby vs binding Rust, mismo proceso.
$LOAD_PATH.unshift File.expand_path("../app/lib", __dir__)
require "text"
app = File.expand_path("../app", __dir__)
o_sx = Text::Soundex.method(:soundex)
o_lv = Text::Levenshtein.method(:distance)
require File.join(app, "rust/soundex-rs/ruby/soundex_rs")
require File.join(app, "rust/levenshtein-rs/ruby/levenshtein_rs")
r_sx = Text::Soundex.method(:soundex)
r_lv = Text::Levenshtein.method(:distance)
abort "no se cargo Rust" if r_sx.source_location == o_sx.source_location

seed = (ENV["SEED"] || 12345).to_i; srand(seed)
alpha = ("a".."z").to_a + ("A".."Z").to_a + %w[ß ẞ ﬁ ﬂ ﬀ ﬃ ŉ ǰ ẖ ẗ ẘ ẙ ẚ İ ı ſ K Å ñ Ñ é ü ø æ œ Σ ς ω Ж я ǅ ǆ ǈ ʼ ̈ ̧ 日 本 😀 👍🏽 - ' . 0 7] + [" ", "\t", " ", "‍"]
str = -> { Array.new(rand(0..14)) { alpha.sample }.join }
run = ->(m, *a) { begin; [:ok, m.call(*a)]; rescue => e; [:err, e.class]; end }
maxes = [nil, false, true, 0, 1, 2, 3, 7, -1, -3, 0.5, 1.0, 2.5, 3.999, -0.0, 10**20, "2", [], 1r]
fails = []; n_sx = n_lv = 0
100_000.times do
  arg = case rand(10) when 0 then Array.new(rand(0..4)) { str.() } when 1 then [str.(), [nil, 1, :s].sample] when 2 then [nil, 1, 2.5, :sym, {}].sample else str.() end
  a, b = run.(o_sx, arg), run.(r_sx, arg); n_sx += 1
  fails << [:soundex, arg, a, b] if a != b
end
100_000.times do
  x, y = str.(), str.(); m = maxes.sample
  a, b = run.(o_lv, x, y, m), run.(r_lv, x, y, m); n_lv += 1
  fails << [:distance, [x, y, m], a, b] if a != b
end
puts "seed #{seed}: soundex #{n_sx - fails.count { _1[0] == :soundex }}/#{n_sx}  distance #{n_lv - fails.count { _1[0] == :distance }}/#{n_lv}"
groups = fails.group_by { |f| [f[0], f[2][0], f[3][0], f[2][0] == :err ? f[2][1] : nil, f[3][0] == :err ? f[3][1] : nil, f[1].is_a?(Array) && f[0] == :distance ? f[1][2].class : nil] }
groups.each { |k, v| puts "#{v.size}x #{k.inspect}  e.g. #{v.first[1].inspect} ruby=#{v.first[2].inspect} rust=#{v.first[3].inspect}" }
