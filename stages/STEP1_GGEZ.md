

PACMAN but as a 1-D hallway written in rust using ggez.

Single hallway, single ghost.

```
r............p.....*
```
r = red ghost start
p = pacman start
. = pellet
* = power pellet

There should be a build script for the pacman, pellet, and power pellet sprites used in the game. The pellet and power pellet are simple one frame sprite sheets, but the red ghost and pacman should have two frames of animation.


# Controls and Movement
Controls should be the left and right arrows.

R to restart the game.

Pacman should continue in the last direction pressed until the opposite direction is pressed.

There should be some space between pellets that pacman moves through so that the animation isn't simply moving from one pellet to the next.