# FIRE:// Neo4j Graph Database

## Overview

This directory contains the Neo4j graph schema and Cypher scripts for the FIRE:// Protocol word library.
The graph transforms the flat `words.json` and `particles.json` into a richly connected knowledge graph
linking trigrams, life domains, emotions, Cantonese phrases, sentence-final particles, and Cangjie encoding.

## Schema

```
(:Trigram)─[:MAPS_TO_LIFE]→(:Life)
(:Trigram)─[:MAPS_TO_EMOTION]→(:Emotion)
(:Trigram)─[:HAS_PARTICLE]→(:Particle)
(:Life)─[:CROSSED_WITH]→(:EmotionPool)←[:PRODUCES]─(:Word)
(:EmotionPool)─[:OF_EMOTION]→(:Emotion)
(:Word)─[:DECOMPOSES_TO]→(:Radical)
(:Radical)─[:IN_ENCODING]→(:Base32Slot)
```

## Files

- `schema.cypher` — constraints and indexes
- `seed_trigrams.cypher` — 8 trigrams with symbols, bits, energy
- `seed_words.cypher` — all 生活×情感→粵語詞 from words.json
- `seed_particles.cypher` — all 卦象→語氣助詞 from particles.json
- `seed_encoding.cypher` — Base32 Cangjie radicals + Base64 hexagram nodes
- `queries.cypher` — example graph queries

## Quick Start

```bash
# Start Neo4j (Docker)
docker run -d --name fire-neo4j \
  -p 7474:7474 -p 7687:7687 \
  -e NEO4J_AUTH=neo4j/firePineapple2026 \
  neo4j:5

# Load schema + data (via cypher-shell)
cat neo4j/schema.cypher | cypher-shell -u neo4j -p firePineapple2026
cat neo4j/seed_trigrams.cypher | cypher-shell -u neo4j -p firePineapple2026
cat neo4j/seed_words.cypher | cypher-shell -u neo4j -p firePineapple2026
cat neo4j/seed_particles.cypher | cypher-shell -u neo4j -p firePineapple2026
cat neo4j/seed_encoding.cypher | cypher-shell -u neo4j -p firePineapple2026
```
