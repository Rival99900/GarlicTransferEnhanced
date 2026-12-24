# Pictures of the items

Draws the 3D pictures of the Save Editor (`src/enhanced/items/m_*.webp`).
Each object is a small model of our own, written as a distance function in
`models.cpp` and drawn by `render.cpp` with one studio light. No model, texture
or picture of a game is used, so the pictures follow the license of the app
(GPL-3.0). The other pictures of that folder, for Resident Evil, are by distrix11
(MIT, `src/enhanced/items/LICENSE-distrix11`).

```
python3 tools/item-pictures/make.py            # every picture
python3 tools/item-pictures/make.py m_katana   # one of them
```

Needs g++ and Pillow. `src/enhanced/save_editor_models.ts` says which picture an
item gets from its name; add a line there after a new model.
