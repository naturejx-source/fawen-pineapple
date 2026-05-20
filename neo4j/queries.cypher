// FIRE:// Protocol — Example Graph Queries
// Copyright (C) 2024-2026 WU, JINXIA (Rucia Woo)

// ===================================================================
// 1. 梅花易數起卦 → 找詞
//    Given upper trigram (life) and lower trigram (emotion), find words
// ===================================================================
MATCH (t_upper:Trigram {name: '坎'})-[:MAPS_TO_LIFE]->(l:Life),
      (t_lower:Trigram {name: '兌'})-[:MAPS_TO_EMOTION]->(e:Emotion),
      (l)-[:CROSSED_WITH]->(pool:EmotionPool)-[:OF_EMOTION]->(e),
      (pool)-[:PRODUCES]->(w:Word)
RETURN l.domain AS life, e.mood AS emotion, collect(w.text) AS words;
// Result: 揾工 × 開心 → [收到offer, 加咗人工, 終於轉工, ...]

// ===================================================================
// 2. 找某個情感下所有生活域的詞（情感地圖）
// ===================================================================
MATCH (e:Emotion {mood: '虛無'})<-[:OF_EMOTION]-(pool:EmotionPool)<-[:CROSSED_WITH]-(l:Life),
      (pool)-[:PRODUCES]->(w:Word)
RETURN l.domain AS life, collect(w.text) AS words
ORDER BY l.domain;

// ===================================================================
// 3. 反向查詢：一個詞屬於什麼生活×情感？
// ===================================================================
MATCH (w:Word {text: 'CV石沉大海'})<-[:PRODUCES]-(pool:EmotionPool)-[:OF_EMOTION]->(e:Emotion),
      (pool)<-[:CROSSED_WITH]-(l:Life)
RETURN w.text, l.domain AS life, e.mood AS emotion;

// ===================================================================
// 4. 卦象 → 語氣助詞（用於 ID 生成尾碼）
// ===================================================================
MATCH (t:Trigram {name: '離'})-[:HAS_PARTICLE]->(p:Particle)
RETURN t.name, t.symbol, collect(p.text) AS particles;

// ===================================================================
// 5. 全路徑：從卦象到完整 ID 組件
//    Simulates the full meihua ID generation path
// ===================================================================
MATCH (upper:Trigram {name: '坎'})-[:MAPS_TO_LIFE]->(l:Life),
      (lower:Trigram {name: '離'})-[:MAPS_TO_EMOTION]->(e:Emotion),
      (l)-[:CROSSED_WITH]->(pool:EmotionPool)-[:OF_EMOTION]->(e),
      (pool)-[:PRODUCES]->(w:Word),
      (upper)-[:HAS_PARTICLE]->(p:Particle)
RETURN upper.symbol + ' ' + upper.name AS upper_gua,
       lower.symbol + ' ' + lower.name AS lower_gua,
       l.domain AS life,
       e.mood AS emotion,
       w.text AS word_candidate,
       p.text AS particle_candidate,
       w.text + p.text AS display_id;

// ===================================================================
// 6. 語義相鄰：找和某個詞「情感相近」的詞（同情感不同生活）
// ===================================================================
MATCH (w:Word {text: '面試官黑面'})<-[:PRODUCES]-(pool:EmotionPool)-[:OF_EMOTION]->(e:Emotion),
      (e)<-[:OF_EMOTION]-(other_pool:EmotionPool)-[:PRODUCES]->(neighbor:Word)
WHERE other_pool <> pool
RETURN e.mood AS shared_emotion,
       other_pool.life AS neighbor_life,
       collect(neighbor.text)[0..3] AS neighbors;

// ===================================================================
// 7. 港魚 NFT 生成查詢：隨機組合兩個不同情感的詞
//    (臭海魚 = 難過/虛無, 香海魚 = 開心/嬲)
// ===================================================================
MATCH (pool_stinky:EmotionPool)-[:OF_EMOTION]->(e1:Emotion)
WHERE e1.mood IN ['難過', '虛無']
WITH pool_stinky, rand() AS r1 ORDER BY r1 LIMIT 1
MATCH (pool_stinky)-[:PRODUCES]->(w1:Word)
WITH w1, rand() AS r2 ORDER BY r2 LIMIT 1
MATCH (pool_fragrant:EmotionPool)-[:OF_EMOTION]->(e2:Emotion)
WHERE e2.mood IN ['開心', '嬲']
WITH w1, pool_fragrant, rand() AS r3 ORDER BY r3 LIMIT 1
MATCH (pool_fragrant)-[:PRODUCES]->(w2:Word)
WITH w1, w2, rand() AS r4 ORDER BY r4 LIMIT 1
RETURN w1.text AS stinky_trait, w2.text AS fragrant_trait,
       w1.text + '但係' + w2.text AS fish_name;
// Example output: "做嚟做去都係咁但係靈感爆發" → 矛盾港魚

// ===================================================================
// 8. 統計：每個生活域有多少詞？
// ===================================================================
MATCH (l:Life)-[:CROSSED_WITH]->(pool:EmotionPool)-[:PRODUCES]->(w:Word)
RETURN l.domain, count(w) AS word_count
ORDER BY word_count DESC;

// ===================================================================
// 9. Base32 編碼查詢：字根 → 編碼位置
// ===================================================================
MATCH (r:Radical:Base32Slot)
RETURN r.char, r.index
ORDER BY r.index;

// ===================================================================
// 10. 跨卦關聯：哪些卦共享相同的語氣助詞？
// ===================================================================
MATCH (t1:Trigram)-[:HAS_PARTICLE]->(p:Particle)<-[:HAS_PARTICLE]-(t2:Trigram)
WHERE t1 <> t2
RETURN p.text AS shared_particle, collect(DISTINCT t1.name) AS trigrams;
