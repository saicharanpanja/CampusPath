# Engine

Die Engine sucht den kürzesten Weg zwischen zwei Räumen in einem Gebäude.
Sie bekommt den `BuildingGraph` vom Parser und benutzt den A*-Algorithmus.

Verantwortlich: Basmala Morsy

## Benutzung

```rust
let (graph, _info) = parser::build_graph("data/json/oett67.json")?;

match engine::find_path(&graph, "A U101", "C U106", false) {
    Some(result) => println!("Kosten: {}", result.total_cost),
    None => println!("Kein Weg gefunden"),
}
```

**Parameter**

- `graph`: der Graph aus `parser::build_graph`
- `start_room`, `goal_room`: Raumnamen wie in der JSON, z. B. `"A U101"` 
    (Leerzeichen am Anfang und Ende sind egal)
- `barrier_free`: `true` = nur barrierefreie Wege (Aufzug statt Treppe)

**Rückgabe**

- `Some(PathResult)` mit `nodes` (Knoten vom Start bis zum Ziel) 
    und `total_cost` (Gesamtkosten des Wegs)
- `None`, wenn ein Raum unbekannt ist, ein Raum keine Tür hat, 
    eine Tür-ID nicht im Graphen existiert 
    oder es keinen Weg gibt (z. B. barrierefrei ohne Aufzug)

## Wie es funktioniert

1. Alle Türen des Startraums sind mögliche Startpunkte, alle Türen des Zielraums sind mögliche Ziele.
2. Eine Warteschlange (`BinaryHeap`) gibt immer den Knoten zuerst heraus, bei dem
   "Kosten bis hier + geschätzte Restkosten" am kleinsten ist.
3. Die Schätzung (`heuristic`) ist die Luftlinie bis zur nächsten Ziel-Tür plus
   125 pro halbem Stockwerk Unterschied. Sie ist nie größer als der echte Weg,
   deshalb findet A* immer den kürzesten Weg.
4. Bei `barrier_free = true` werden Treppen-Kanten (`NBF`) übersprungen.
5. Sobald eine Ziel-Tür erreicht ist, baut `reconstruct_path` den Weg rückwärts zusammen.

## Ausprobieren

Alle Tests:

```bash
cargo test -p engine
```

Einen Weg im echten Gebäude suchen (`bf` am Ende = barrierefrei):

```bash
cargo run -p engine --example route -- "A U101" "C U106"
cargo run -p engine --example route -- "A 001" "A U101" bf
```

## Dateien

- `src/lib.rs`: `find_path`, `heuristic`, `reconstruct_path` und Unit-Tests mit kleinen Test-Graphen
- `tests/real_building.rs`: Tests mit dem echten Gebäude (Oettingenstraße 67, `data/json/oett67.json`)
- `examples/route.rs`: kleines Programm, das einen Weg im echten Gebäude sucht und Kosten, Anzahl Knoten, Start und Ziel ausgibt