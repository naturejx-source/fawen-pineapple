// FIRE:// Protocol — 8 Trigrams + Life/Emotion Mappings
// Copyright (C) 2024-2026 WU, JINXIA (Rucia Woo)

// === Create 8 Trigrams ===
CREATE (t:Trigram {name: '乾', symbol: '☰', bits: '111', energy: '不穩定能量，被雷劈，隨時要變', index: 0});
CREATE (t:Trigram {name: '坤', symbol: '☷', bits: '000', energy: '冷冷的空隙，烏龜，沉默', index: 1});
CREATE (t:Trigram {name: '震', symbol: '☳', bits: '001', energy: '承載壓力，很重的感覺', index: 2});
CREATE (t:Trigram {name: '巽', symbol: '☴', bits: '110', energy: '表面被壓，底下裂縫蔓延，等翻盤', index: 3});
CREATE (t:Trigram {name: '坎', symbol: '☵', bits: '010', energy: '上下夾攻中間，裂開的眼睛', index: 4});
CREATE (t:Trigram {name: '離', symbol: '☲', bits: '101', energy: '中間覺醒但被圍困，不安變強', index: 5});
CREATE (t:Trigram {name: '艮', symbol: '☶', bits: '100', energy: '藤甲馬甲，烏龜伸頭，防守試探', index: 6});
CREATE (t:Trigram {name: '兌', symbol: '☱', bits: '011', energy: '陰陽反轉，底層清醒，看到真相', index: 7});

// === Create 8 Life Domains ===
CREATE (:Life {domain: '事業', index: 0});
CREATE (:Life {domain: '屋企', index: 1});
CREATE (:Life {domain: '變動', index: 2});
CREATE (:Life {domain: '出行', index: 3});
CREATE (:Life {domain: '揾工', index: 4});
CREATE (:Life {domain: '創作', index: 5});
CREATE (:Life {domain: '等待', index: 6});
CREATE (:Life {domain: '拍拖', index: 7});

// === Create 8 Emotions ===
CREATE (:Emotion {mood: '焦躁', index: 0});
CREATE (:Emotion {mood: '無感', index: 1});
CREATE (:Emotion {mood: '驚', index: 2});
CREATE (:Emotion {mood: '期待', index: 3});
CREATE (:Emotion {mood: '難過', index: 4});
CREATE (:Emotion {mood: '嬲', index: 5});
CREATE (:Emotion {mood: '虛無', index: 6});
CREATE (:Emotion {mood: '開心', index: 7});

// === Trigram → Life mappings ===
MATCH (t:Trigram {name: '乾'}), (l:Life {domain: '事業'}) CREATE (t)-[:MAPS_TO_LIFE]->(l);
MATCH (t:Trigram {name: '坤'}), (l:Life {domain: '屋企'}) CREATE (t)-[:MAPS_TO_LIFE]->(l);
MATCH (t:Trigram {name: '震'}), (l:Life {domain: '變動'}) CREATE (t)-[:MAPS_TO_LIFE]->(l);
MATCH (t:Trigram {name: '巽'}), (l:Life {domain: '出行'}) CREATE (t)-[:MAPS_TO_LIFE]->(l);
MATCH (t:Trigram {name: '坎'}), (l:Life {domain: '揾工'}) CREATE (t)-[:MAPS_TO_LIFE]->(l);
MATCH (t:Trigram {name: '離'}), (l:Life {domain: '創作'}) CREATE (t)-[:MAPS_TO_LIFE]->(l);
MATCH (t:Trigram {name: '艮'}), (l:Life {domain: '等待'}) CREATE (t)-[:MAPS_TO_LIFE]->(l);
MATCH (t:Trigram {name: '兌'}), (l:Life {domain: '拍拖'}) CREATE (t)-[:MAPS_TO_LIFE]->(l);

// === Trigram → Emotion mappings ===
MATCH (t:Trigram {name: '乾'}), (e:Emotion {mood: '焦躁'}) CREATE (t)-[:MAPS_TO_EMOTION]->(e);
MATCH (t:Trigram {name: '坤'}), (e:Emotion {mood: '無感'}) CREATE (t)-[:MAPS_TO_EMOTION]->(e);
MATCH (t:Trigram {name: '震'}), (e:Emotion {mood: '驚'}) CREATE (t)-[:MAPS_TO_EMOTION]->(e);
MATCH (t:Trigram {name: '巽'}), (e:Emotion {mood: '期待'}) CREATE (t)-[:MAPS_TO_EMOTION]->(e);
MATCH (t:Trigram {name: '坎'}), (e:Emotion {mood: '難過'}) CREATE (t)-[:MAPS_TO_EMOTION]->(e);
MATCH (t:Trigram {name: '離'}), (e:Emotion {mood: '嬲'}) CREATE (t)-[:MAPS_TO_EMOTION]->(e);
MATCH (t:Trigram {name: '艮'}), (e:Emotion {mood: '虛無'}) CREATE (t)-[:MAPS_TO_EMOTION]->(e);
MATCH (t:Trigram {name: '兌'}), (e:Emotion {mood: '開心'}) CREATE (t)-[:MAPS_TO_EMOTION]->(e);
