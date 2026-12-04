

With

https://github.com/russjohnson09/godot-tetris

I made some progress on a rust based tetris core that separated the visuals with the core game logic but the core game logic didn't include enough details on the state and events to actually display and use sound effects properly.

```
[workspace]
members = ["app", "tetris_core", "tetris_godot"]
resolver = "2"
```


So for pac I will want to start a workspace with 2 members

the ggez_app and the pacman_core.


Then I will get into adding the pacman_godot extension.


ggez_app will use some placeholder sprites it would be able to do a simple 2 frame animation and some basic sound effects.

There is a playable game area in the center with a margin on either side for the UI.