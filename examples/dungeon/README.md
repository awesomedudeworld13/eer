# A game in the terminal

Go down five levels, find the crown, and come out alive:

```
         #.#........#####......./
      ####..............@.........
     #......r...##########
     #..........#
     #.....!....#
     ############
Level 1  Health 30/30  Strength 7  Armor 0  Bag: 1 a potion, 2 a potion
```

```
eer run examples/dungeon/dungeon.eer          the same dungeon each time
eer run examples/dungeon/dungeon.eer 42       another one
eer run examples/dungeon/dungeon.eer 100 test the computer plays 100 games
```

| File | What is in it |
|---|---|
| `dungeon.eer` | `main`, the commands, and many games one after the other |
| `Game.eer` | what happens in a turn, and the picture |
| `Level.eer` | makes rooms and tunnels, and knows what can be seen from where |
| `Things.eer` | the monsters and the items, whose use is a lambda |
| `Robot.eer` | a player that only knows what you would see |

Monsters find their way with `search`, which also shows the robot where to go. A saved game is a small JSON file with all keys so far, since the same keys always lead to the same game.

The robot wins 179 of the first 200 dungeons, in about 1,100 turns each.
