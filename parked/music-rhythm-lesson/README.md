# Parked: the "count notes and rests in 4/4" lesson from Zuujis Music

Zuujis Music is for making music; teaching belongs in Zuujis Learn. This is the second music lesson as it was
written for Zuujis Music's browser page, kept here so it can be ported later or dropped.

- `rhythm.rs`: builds the rounds (notes and rests that fill one 4/4 bar) and engraves them with acorde.
- `lesson.patch`: the matching changes to Zuujis Music's editor crate, page, script, style and teaching notes
  (apply with `git apply` in a Zuujis Music checkout).

Zuujis Learn already has `counting` and `note-lengths` lessons in the music subject; compare them before porting.
Nothing here is built or linked into the app.
