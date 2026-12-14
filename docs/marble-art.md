# 玉はこびラボの画像

組み込みの imagegen で、ラボの背景と盤面で使う小物を生成した。ゲーム用の素材は縮小し、小物のアルファチャンネルを保持した。

| ゲーム内素材 | yyassets の原本 |
| --- | --- |
| [marble_lab.jpg](../assets/images/marble_lab.jpg) | `backgrounds/programming-game/exec-2e6f61dd-73a8-4ec8-b0e9-3df5ee68ceca.png` |
| [marble_sprites.png](../assets/images/marble_sprites.png) | `items/programming-game/exec-de9488c3-9912-43f7-abd0-85c50f9c1b9a.png` |

## 背景の生成プロンプト

```text
Use case: illustration-story. Asset type: wide landscape header illustration for a Japanese grade-school coding adventure "Pico's marble delivery lab". A lush seaside island with a whimsical open-air toy robotics workshop built from pale limestone, teal wood and brass, sunny morning, azure sea seen behind the building. The foreground is a tactile tabletop board with clean turquoise grid inlays, a glossy coral marble and glowing round brass socket, separated by a couple of chunky slate obstacle blocks. Strong readable focal point near middle to right, distant rounded hills, travel-poster color, polished handcrafted children's adventure storybook look with chunky 3D toy shapes and soft painterly detailing. Composition should remain attractive when cropped to a very wide short banner; keep action within the middle vertical third. No lettering, no people, no logos, no watermark, no representational UI. Landscape 3:2.
```

## 小物の生成プロンプト

```text
Use case: illustration-story. Asset type: one transparent sprite texture atlas for the board in a Japanese child's coding adventure. Wide landscape 3:2, three columns and two rows of invisible equal square cells. Precisely position the centers of six independent objects at x=1/6, 1/2, 5/6 and y=1/4, 3/4. Each sprite occupies at most 77% of its cell with ample transparent gutter. Top row left to right: glossy coral-orange toy marble with reflected gold swirl; glossy cobalt-blue toy marble with pale cyan swirl; glossy emerald-green toy marble with pale mint swirl. All three have equal dimensions and recognizable spherical silhouettes. Bottom row left to right: a pair of interlocked deep-blue and charcoal stone obstacle cubes viewed from slightly above; a round brass and mint-green delivery socket seen almost from above with a dark teal middle, visibly a hollow goal for the marble; a tiny gold wrench and turquoise wooden handled paintbrush joined as a friendly editor token. Give all items rich, toy-like rounded 3D forms and painterly surfaces. True alpha transparency around all objects, no cast shadow, no floor, no borders, no letters, no text, no watermark. Keep distinct silhouettes readable when scaled down to 40px.
```
