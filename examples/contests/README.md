# Contest problems, solved in Eer

Programs for real contests, written as someone would in a contest. The problems themselves are on the pages of the contests, under the names in the first line of each program. Each `.in` file is a small input of our own, and `.expected` is the answer to it:

```
eer examples/contests/usaco/ski_slope.eer < examples/contests/usaco/ski_slope.in
```

## Results

The USACO and ICPC programs ran on all official test data. Where a problem has several right answers, the ICPC judges' own checkers decided; for four problems of USACO, we wrote the checkers. The time is that of the slowest test, on one processor, with a normal `eer build`. Our own small inputs are also part of `cargo test`, except for the two problems that talk to a judge.

### USACO, US Open 2025: 10 of 10 solved

| Problem | Tests | Time |
|---|---|---|
| Bronze 1: [hoof_paper_scissors](usaco/hoof_paper_scissors.eer) | 12 | 0.08 s |
| Bronze 2: [cow_photos](usaco/cow_photos.eer) | 11 | 0.12 s |
| Bronze 3: [mooin_time](usaco/mooin_time.eer) | 11 | 0.07 s |
| Silver 1: [sequence_construction](usaco/sequence_construction.eer) | 18 | 0.01 s |
| Silver 2: [compatible_pairs](usaco/compatible_pairs.eer) | 12 | 0.13 s |
| Silver 3: [ski_slope](usaco/ski_slope.eer) | 17 | 0.28 s |
| Gold 1: [moo_decomposition](usaco/moo_decomposition.eer) | 25 | 0.03 s |
| Gold 2: [election_queries](usaco/election_queries.eer) | 15 | 0.59 s |
| Gold 3: [oohmoo_milk](usaco/oohmoo_milk.eer) | 20 | 0.05 s |
| Platinum 1: [forklift_certified](usaco/forklift_certified.eer) | 16 | 0.43 s |

### USACO Platinum, season 2024-25: 12 of 12 solved

The hardest division, all four contests. The limits are those for C++; Java gets twice as much there.

| Problem | Tests | Time | Limit |
|---|---|---|---|
| December 1: [all_pairs_similarity](usaco/all_pairs_similarity.eer) | 15 | 1.13 s | 2 s |
| December 2: [mooin_time_platinum](usaco/mooin_time_platinum.eer) | 18 | 0.55 s | 3 s |
| December 3: [maximize_minimum_difference](usaco/maximize_minimum_difference.eer) | 20 | 0.26 s | 4 s |
| January 1: [dfs_order](usaco/dfs_order.eer) | 23 | 0.36 s | 2 s |
| January 2: [shock_wave](usaco/shock_wave.eer) | 14 | 0.21 s | 2 s |
| January 3: [watering_the_plants](usaco/watering_the_plants.eer) | 19 | 0.27 s | 2 s |
| February 1: [min_max_subarrays](usaco/min_max_subarrays.eer) | 13 | 0.36 s | 3 s |
| February 2: [transforming_pairs](usaco/transforming_pairs.eer) | 19 | 0.41 s | 2 s |
| February 3: [true_or_false_test](usaco/true_or_false_test.eer) | 20 | 0.58 s | 3 s |
| US Open 1: [forklift_certified](usaco/forklift_certified.eer) | 16 | 0.43 s | 2 s |
| US Open 2: [lazy_sort](usaco/lazy_sort.eer) | 15 | 0.23 s | 2 s |
| US Open 3: [package_pickup](usaco/package_pickup.eer) | 20 | 0.30 s | 4 s |

### USACO Platinum, season 2025-26: 12 of 12 solved

Again all four contests of the hardest division, solved without looking at the published solutions. Blast Damage and Min Max Subarrays II accept every right answer, so we wrote checkers for them.

| Problem | Tests | Time | Limit |
|---|---|---|---|
| First 1: [hoof_paper_scissors_triples](usaco/hoof_paper_scissors_triples.eer) | 21 | 0.10 s | 2 s |
| First 2: [lineup_counting_queries](usaco/lineup_counting_queries.eer) | 21 | 0.05 s | 2 s |
| First 3: [pluses_and_minuses](usaco/pluses_and_minuses.eer) | 22 | 0.04 s | 2 s |
| Second 1: [circle_of_cows](usaco/circle_of_cows.eer) | 22 | 0.25 s | 2 s |
| Second 2: [cow_circle](usaco/cow_circle.eer) | 15 | 0.73 s | 6 s |
| Second 3: [dynamic_instability](usaco/dynamic_instability.eer) | 23 | 0.09 s | 2 s |
| Third 1: [all_pairs_shortest_paths](usaco/all_pairs_shortest_paths.eer) | 21 | 0.18 s | 2 s |
| Third 2: [blast_damage](usaco/blast_damage.eer) | 13 | 0.13 s | 2 s |
| Third 3: [min_max_subarrays_2](usaco/min_max_subarrays_2.eer) | 14 | 0.11 s | 2 s |
| US Open 1: [arranging_cows](usaco/arranging_cows.eer) | 16 | 0.23 s | 2 s |
| US Open 2: [haybale_stacks](usaco/haybale_stacks.eer) | 21 | 0.28 s | 2.5 s |
| US Open 3: [perfect_binary_trees](usaco/perfect_binary_trees.eer) | 21 | 0.22 s | 2 s |

### ICPC: NWERC 2026, 12 of 12 solved

The regional contest of northwestern Europe, from November 2026. For J and L, we took the idea from the slides of the jury and wrote the program ourselves. I runs three times for each test: twice to send a message, and once to read both of them where they overlap.

| Problem | Tests | Time | Limit |
|---|---|---|---|
| A: [autobahn](icpc/autobahn.eer) | 65 | 0.11 s | 4 s |
| B: [branch_manager](icpc/branch_manager.eer) | 78 | 0.42 s | 6 s |
| C: [casting_spells](icpc/casting_spells.eer) | 54 | 0.61 s | 8 s |
| D: [db_adventures](icpc/db_adventures.eer) | 50 | 0.16 s | 4 s |
| E: [explosive_experiment](icpc/explosive_experiment.eer) | 110 | 0.01 s | 1 s |
| F: [fighting_food_waste](icpc/fighting_food_waste.eer) | 100 | 0.07 s | 3 s |
| G: [german_bureaucracy](icpc/german_bureaucracy.eer) | 138 | 0.04 s | 3 s |
| H: [have_you_been](icpc/have_you_been.eer) | 83 | 0.02 s | 2 s |
| I: [involuted_interference](icpc/involuted_interference.eer) | 178 | 0.01 s | 2 s |
| J: [journeying_contestant](icpc/journeying_contestant.eer) | 122 | 1.44 s | 8 s |
| K: [karlsruhe_commute](icpc/karlsruhe_commute.eer) | 78 | 0.09 s | 6 s |
| L: [long_shot](icpc/long_shot.eer) | 88 | 1.25 s | 8 s |

### ICPC: NWERC 2025, 12 of 12 solved

The same contest one year earlier, from the problem statements alone. H runs again on the rooms that it has changed itself, and has to change them back.

| Problem | Tests | Time | Limit |
|---|---|---|---|
| A: [arcade_crane](icpc/arcade_crane.eer) | 94 | 0.01 s | 2 s |
| B: [bisecting_bargain](icpc/bisecting_bargain.eer) | 212 | 0.14 s | 2 s |
| C: [canal_crossing](icpc/canal_crossing.eer) | 82 | 0.06 s | 4 s |
| D: [dreamcatcher](icpc/dreamcatcher.eer) | 88 | 0.01 s | 1 s |
| E: [erratic_lights](icpc/erratic_lights.eer) | 178 | 0.01 s | 2 s |
| F: [fair_share](icpc/fair_share.eer) | 101 | 0.01 s | 3 s |
| G: [group_photo](icpc/group_photo.eer) | 146 | 0.06 s | 4 s |
| H: [hasty_haul](icpc/hasty_haul.eer) | 68 | 0.02 s | 3 s |
| I: [illuminated_stalls](icpc/illuminated_stalls.eer) | 150 | 2.95 s | 8 s |
| J: [juggling_keys](icpc/juggling_keys.eer) | 102 | 0.08 s | 5 s |
| K: [kit_finding](icpc/kit_finding.eer) | 139 | 0.01 s | 2 s |
| L: [last_christmas](icpc/last_christmas.eer) | 71 | 0.01 s | 1 s |

### ICPC: BAPC 2022, 12 of 12 solved

The preliminary contest of Belgium, the Netherlands and Luxembourg.

| Problem | Tests | Time | Limit |
|---|---|---|---|
| A: [adjusted_average](icpc/adjusted_average.eer) | 36 | 1.85 s | 8 s |
| B: [bellevue](icpc/bellevue.eer) | 50 | 0.05 s | 1 s |
| C: [crashing_computer](icpc/crashing_computer.eer) | 36 | 0.01 s | 4 s |
| D: [dividing_dna](icpc/dividing_dna.eer) | 48 | 0.42 s | 2 s |
| E: [equalising_audio](icpc/equalising_audio.eer) | 38 | 0.04 s | 4 s |
| F: [failing_flagship](icpc/failing_flagship.eer) | 34 | 0.00 s | 1 s |
| G: [grinding_gravel](icpc/grinding_gravel.eer) | 97 | 0.09 s | 4 s |
| H: [house_numbering](icpc/house_numbering.eer) | 46 | 0.13 s | 4 s |
| I: [imperial_units](icpc/imperial_units.eer) | 39 | 0.03 s | 4 s |
| J: [jagged_skyline](icpc/jagged_skyline.eer) | 64 | 0.37 s | 4 s |
| K: [kiosk_construction](icpc/kiosk_construction.eer) | 39 | 0.10 s | 8 s |
| L: [lowest_latency](icpc/lowest_latency.eer) | 100 | 0.43 s | 5 s |

### UIL Computer Science, State 2025: 12 programs

The packet of the judges only prints a part of the larger inputs, so these are checked in two ways:

| Problems | Checked with |
|---|---|
| `aspen` `amelia` `annabella` `guillermo` `heidi` `holden` | everything the judges use: all right |
| `liza` | all 70 inputs; the packet prints 15 of the 70 answers, and those are right |
| `marshall` `mitchell` `nate` `wang` `willson` | our own random inputs, compared with slow and simple programs: all right. Inputs as large as the largest of the judges take at most 2.3 s |

## Compared with Java and C++

The same method in each language, each on one large input:

| | Eer | Java | C++ (gcc) | C++ (clang) |
|---|---|---|---|---|
| Election Queries | 0.52 s | 0.84 s | 0.40 s | 0.42 s |
| Ski Slope | 0.24 s | 0.60 s | | |
| Adjusted Average | 1.84 s | 0.34 s | 0.41 s | 2.00 s |

*Adjusted Average* is a bad case. Its inner loop moves one of two ends, depending on a sum. clang turns that into code without a jump, which is slow here since the jump would nearly always go the same way. C++ has the same problem with clang. With `EER_CC=gcc`, Eer needs 0.45 s.
