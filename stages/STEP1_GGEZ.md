

PACMAN but as a 1-D hallway written in rust using ggez. Any scripts used to generate game assets should also stay in rust unless there is some justifiable reason to use something else.

Single hallway, single ghost.

```
r............p.....*
```
r = red ghost start
p = pacman start
. = pellet
* = power pellet

There should be a bin script to initialize placeholder red ghost, scared ghost, pacman, pellet, and power pellet sprites used in the game that are placed in the ../assets directory. The ghost should have a facing direction indicated his looking direction which can be changed using a horizontal flip. The pacman sprite should be centered so that his facing direction can be adjusted using horizontal flips and rotation for up and down.

The pellet and power pellet are simple one frame sprite sheets, but the red ghost and pacman should have two frames of animation. The red ghost moves its tendrils / leg like appendages and pacman opens and closes his mouth.


# Controls and Movement
Controls should be the left and right arrows.

R to restart the game.

Pacman should continue in the last direction pressed until the opposite direction is pressed.

There should be some space between pellets that pacman moves through so that the animation isn't simply moving from one pellet to the next.