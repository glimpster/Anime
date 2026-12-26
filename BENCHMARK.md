# The benchmark

Every new picture of this engine is compared with the greatest scenes of anime. A picture that falls below them does not count as finished.

## How it works

1. We took 28 still pictures from eight famous anime. The pictures belong to their studios, so they are not stored here. Only their numbers are stored, in `crates/kagami/src/benchmark.rs`.
2. The engine draws our own scenes and measures them in the same way.
3. Every number has a limit. The limit comes from the 28 pictures. The two most extreme pictures do not count, because even a great picture is unusual in one way.
4. A scene that misses one limit fails the command and the tests.

```bash
cargo run --release -- benchmark
```

## What the numbers show

| Number | Meaning | Wanted |
| --- | --- | --- |
| range of tones | distance between the darkest and the brightest parts | more |
| large shapes | how different the large areas are | more |
| fine drawing | strength of the small details | more |
| painted area | share of the picture that is not empty | more |
| strength of colour | how strong all colours are together | less |
| face apart from place | difference between the colour of the face and the colour around it | less |
| calm face | share of the face that has one single tone | more |

## What the numbers do not show

The numbers cannot see whether a drawing is good. They cannot see a wrong hand, a stiff body or an empty look. So a picture must also pass these questions. Answer them with our picture and the reference pictures side by side.

1. Does the person belong to the place? The light of the place must lie on the skin, the hair and the clothes.
2. Does the face have one main tone and only a few small shapes in the other tone?
3. Does the person have a body with a weight and a posture?
4. Is the hair made of a few large locks with a clear outline?
5. Is the background painted with the same care as the person?
6. Does the picture tell something without words?

If a picture fails, change the picture. Do not change the limits.

## Rules for a natural face

We measured faces in half profile from the reference films. The distance from the eyes to the chin is 200 units.

1. The eyes lie below the middle of the head. The hair reaches about 280 units above them.
2. The face is wide: about 235 units from the far cheek to the front of the ear.
3. The near eye is about 60 units wide and the far eye about 43. The upper lid is one thick dark shape. The lower lid is only a short line.
4. The nose is a small curve at its tip, about 70 units below the eyes, and one dot. A line along the whole nose looks hard and unnatural.
5. The mouth lies about 125 units below the eyes.
6. The far side of the face runs close along the far eye. The jaw line rises slowly from the chin and fades before the ear.
7. Hair is one mass with a sharp outline of curved points. There are only a few lines inside.
8. A face in the shade stays warm and bright. The light reaches only the far cheek and the edge of the nose.

A new face starts from these numbers. `crates/kagami/src/cast/keys.rs` holds all heads, and `kagami model <name>` shows one of them alone.

## The reference pictures

They come from *Attack on Titan*, *Cowboy Bebop*, *The End of Evangelion*, *Frieren*, *Ghost in the Shell*, *Vinland Saga*, *Weathering with You* and *The Garden of Words*.

## The greatest scenes

No single list is accepted by everyone. Most lists are votes by fans or the choice of one author. These scenes and films are named again and again:

- *Akira*: the motorcycle slides to a stop. *Cowboy Bebop*: the last scene. *Death Note*: L shows himself. *Attack on Titan*: the colossal titan looks over the wall. Source: [The Anime Elitist](https://theanimeelitist.substack.com/p/top-10-most-iconic-anime-moments)
- 23 anime scenes among the 100 that shaped animation, chosen by Vulture. Source: [Otaku USA](https://otakuusamagazine.com/23-anime-sequences-shaped-animation-vulture/)
- *Violet Evergarden*: the leap over the lake. Source: [WatchMojo](https://www.watchmojo.com/blog/2018/07/14/top-5-violet-evergarden-moments)
- *The Garden of Words*: the garden in the rain. Source: [SlashFilm](https://www.slashfilm.com/563005/the-15-most-beautiful-animated-movies-ever/)

## Rules for our own pictures

- Never copy a character, a costume or a composition from the references. Learn how they use light, tone and shape, and draw something new.
- Add a new scene to `SCENES` in `benchmark.rs`. The tests then check it forever.
