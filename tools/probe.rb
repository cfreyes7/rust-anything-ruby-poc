$LOAD_PATH.unshift File.expand_path("../app/lib", __dir__)
require "text"
app = File.expand_path("../app", __dir__)
orig_mod = Text::Levenshtein.method(:distance)
cases = [["f\xF6o".dup.force_encoding("ISO-8859-1"), "foo"], ["fran\xE7ais".dup.force_encoding("ISO-8859-1"), "fran\xE6ais".dup.force_encoding("ISO-8859-1")], ["\xFF\xFE".dup.force_encoding("BINARY"), "a"], ["caf\xC3".dup, "cafe"]]
before = cases.map { |a, b| (Text::Levenshtein.distance(a, b) rescue "#{$!.class}") }
require File.join(app, "rust/levenshtein-rs/ruby/levenshtein_rs")
after = cases.map { |a, b| (Text::Levenshtein.distance(a, b) rescue "#{$!.class}: #{$!.message[0, 60]}") }
mixin = Class.new { include Text::Levenshtein }.new
puts "modulo  -> #{Text::Levenshtein.method(:distance).source_location.inspect}"
puts "mixin   -> #{mixin.method(:distance).source_location.inspect}"
cases.each_with_index { |(a, b), i| puts "#{a.encoding}/#{a.valid_encoding?}: ruby=#{before[i].inspect} rust=#{after[i].inspect}" }
