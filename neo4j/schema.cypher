// FIRE:// Protocol — Neo4j Graph Schema
// Copyright (C) 2024-2026 WU, JINXIA (Rucia Woo)
// AGPL-3.0

// === Constraints ===
CREATE CONSTRAINT trigram_name IF NOT EXISTS FOR (t:Trigram) REQUIRE t.name IS UNIQUE;
CREATE CONSTRAINT life_domain IF NOT EXISTS FOR (l:Life) REQUIRE l.domain IS UNIQUE;
CREATE CONSTRAINT emotion_mood IF NOT EXISTS FOR (e:Emotion) REQUIRE e.mood IS UNIQUE;
CREATE CONSTRAINT word_text IF NOT EXISTS FOR (w:Word) REQUIRE w.text IS UNIQUE;
CREATE CONSTRAINT particle_text IF NOT EXISTS FOR (p:Particle) REQUIRE p.text IS UNIQUE;
CREATE CONSTRAINT radical_char IF NOT EXISTS FOR (r:Radical) REQUIRE r.char IS UNIQUE;
CREATE CONSTRAINT base32_index IF NOT EXISTS FOR (b:Base32Slot) REQUIRE b.index IS UNIQUE;
CREATE CONSTRAINT hexagram_index IF NOT EXISTS FOR (h:Hexagram) REQUIRE h.index IS UNIQUE;
CREATE CONSTRAINT emotion_pool_key IF NOT EXISTS FOR (ep:EmotionPool) REQUIRE ep.key IS UNIQUE;

// === Indexes ===
CREATE INDEX trigram_symbol IF NOT EXISTS FOR (t:Trigram) ON (t.symbol);
CREATE INDEX word_life_emotion IF NOT EXISTS FOR (w:Word) ON (w.life, w.emotion);
CREATE INDEX radical_base32_idx IF NOT EXISTS FOR (r:Radical) ON (r.base32_index);
