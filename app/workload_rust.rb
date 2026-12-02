# Carga realista: deduplicacion difusa de nombres de clientes (fuzzy matching).
$LOAD_PATH.unshift File.join(__dir__, "lib")
require "text"
require_relative "rust/soundex-rs/ruby/soundex_rs"
require_relative "rust/levenshtein-rs/ruby/levenshtein_rs"

srand(42)
first = %w[Carlos Fabian Maria Jose Luis Ana Andres Camila Juan Valentina Sebastian Daniela Alejandro Sofia Nicolas]
last  = %w[Reyes Gomez Rodriguez Martinez Hernandez Lopez Gonzalez Perez Sanchez Ramirez Torres Florez Rivera Castro]
def typo(s)
  i = rand(s.size); case rand(3)
  when 0 then s[0...i] + s[i + 1..].to_s
  when 1 then s[0...i] + ("a".."z").to_a.sample + s[i..]
  else s
  end
end
names = Array.new(600) { "#{first.sample} #{last.sample}" }
noisy = names.map { |n| typo(n) }

dups = 0
noisy.each_with_index do |a, i|
  ((i + 1)...noisy.size).each do |j|
    b = noisy[j]
    next unless Text::Soundex.soundex(a.split.last) == Text::Soundex.soundex(b.split.last)
    dups += 1 if Text::Levenshtein.distance(a, b) <= 2
  end
end
puts "posibles duplicados: #{dups}"
