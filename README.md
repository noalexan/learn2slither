# learn2slither

## Trained models

Each model was scored on 1,024 games on a 10x10 board, with learning disabled
and the same move limit as demo mode. One session is one game, so
sessions = populations × generations.

| Sessions | Model | Mean max length | Best length | Games reaching length 10 |
|---:|---|---:|---:|---:|
| 1 | [`1p1g`](models/learn2slither_1p1g.qTable) | 3.18 | 6 | 0% |
| 8 (2^3) | [`1p8g`](models/learn2slither_1p8g.qTable) | 3.16 | 6 | 0% |
| 10 | [`1p10g`](models/learn2slither_1p10g.qTable) | 3.48 | 8 | 0% |
| 32 (2^5) | [`1p32g`](models/learn2slither_1p32g.qTable) | 3.87 | 10 | 0.1% |
| 100 | [`1p100g`](models/learn2slither_1p100g.qTable) | 4.21 | 12 | 0.8% |
| 512 (2^9) | [`1p512g`](models/learn2slither_1p512g.qTable) | 12.84 | 33 | 66.2% |
| 1,024 (2^10) | [`1p1024g`](models/learn2slither_1p1024g.qTable) | 18.61 | 34 | 83.9% |
| 8,192 (2^13) | [`1p8192g`](models/learn2slither_1p8192g.qTable) | 24.95 | 46 | 98.9% |
| 262,144 (2^18) | [`64p4096g`](models/learn2slither_64p4096g.qTable) | 26.91 | 45 | 99.7% |
| 33,554,432 (2^25) | [`1024p32768g`](models/learn2slither_1024p32768g.qTable) | 26.31 | 49 | 99.8% |
| 33,554,432 (2^25) | [`4096p8192g`](models/learn2slither_4096p8192g.qTable) | 27.65 | 51 | 99.8% |
