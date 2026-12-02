# Genera inputs.jsonl reales para soundex y distance (gema text).
require "json"; require "yaml"
app = ARGV[0]
srand(7)
first = %w[Carlos Fabian Maria Jose Luis Ana Andres Camila Juan Valentina Sebastian Daniela Alejandro Sofia Nicolas]
last  = %w[Reyes Gomez Rodriguez Martinez Hernandez Lopez Gonzalez Perez Sanchez Ramirez Torres Florez Rivera Castro]
yml = YAML.load_file(File.join(app, "test/data/soundex.yml")).keys.map(&:to_s)
tricky = ["", " ", "123", "a", "A", "ß", "Straße", "ıi", "İstanbul", "ﬁsh", "Ñandú", "Müller", "Ølsen",
          "O'Brien", "Mc-Donald", "x y z", "Ashcraft", "Tymczak", "Pfister", "Honeyman", "Jackson",
          "Washington", "Lee", "Gutierrez", "AEIOUY", "BFPV", "HWHW", "Schwarzenegger", "日本", "Ω", "\t\n"]
def typo(s)
  return s if s.empty?
  i = rand(s.size)
  case rand(4)
  when 0 then s[0...i] + s[i + 1..].to_s
  when 1 then s[0...i] + ("a".."z").to_a.sample + s[i..]
  when 2 then s.reverse
  else s.swapcase
  end
end
names = Array.new(150) { "#{first.sample} #{last.sample}" }
out = []
(yml + tricky + names + last).each { |s| out << { fn: "soundex", args: [s] } }
10.times { out << { fn: "soundex", args: [Array.new(rand(0..6)) { (yml + tricky + last).sample }] } }
out << { fn: "soundex", args: [["Reyes", nil, "Gomez"]] }
out << { fn: "soundex", args: [[["nested"]]] }
out << { fn: "soundex", args: [42] }
out << { fn: "soundex", args: [3.5] }
out << { fn: "soundex", args: [true] }
File.write(File.join(app, "rust/soundex-rs/inputs.jsonl"), out.map(&:to_json).join("\n") + "\n")

pairs = [%w[test test], %w[test tent], %w[gumbo gambol], %w[kitten sitting], ["foo", ""], ["", ""], ["a", ""],
         ["föo", "foo"], ["français", "francais"], ["français", "franæais"], ["私の名前はポールです", "ぼくの名前はポールです"],
         ["0123456789", "abcdefghijklmnopqrstuvwxyz"], ["", "cat"], ["cat", ""], ["Straße", "Strasse"], ["😀a", "a😀"]]
pairs += Array.new(220) { n = "#{first.sample} #{last.sample}"; [n, typo(n)] }
pairs += Array.new(60) { ["#{first.sample} #{last.sample}", "#{first.sample} #{last.sample}"] }
pairs += Array.new(20) { [Array.new(rand(30..120)) { ("a".."e").to_a.sample }.join, Array.new(rand(30..120)) { ("a".."e").to_a.sample }.join] }
lev = []
pairs.each do |a, b|
  lev << { fn: "distance", args: [a, b] }
  lev << { fn: "distance", args: [a, b, nil] }
  [0, 1, 2, 3, 5, 10, 100].sample(3).each { |m| lev << { fn: "distance", args: [a, b, m] } }
end
pairs.first(16).each do |a, b|
  [-1, -5, 2.5, 0.5, false, -0.0, 1.0].each { |m| lev << { fn: "distance", args: [a, b, m] } }
end
# max fraccionario sobre pares aleatorios: el original devuelve max cuando x lo supera (hallado por mutacion)
pairs.sample(120).each { |a, b| lev << { fn: "distance", args: [a, b, [0.5, 1.5, 2.5, 3.999].sample] } }
lev << { fn: "distance", args: ["TOo", "A", 2.5] }
lev << { fn: "distance", args: ["a", 1] }
lev << { fn: "distance", args: [nil, "a"] }
lev << { fn: "distance", args: ["abc", "abd", "2"] }
File.write(File.join(app, "rust/levenshtein-rs/inputs.jsonl"), lev.map(&:to_json).join("\n") + "\n")
puts "soundex #{out.size}  distance #{lev.size}"
