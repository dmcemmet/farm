# Writing

How people in Wickmere talk, in English and in Polish. Every rule here comes from a mistake that was made, and most of them more than once. Read it before writing a line, and go down the list at the end before committing one.

`crates/sim/data/talk/<id>.txt` holds what somebody says; `crates/sim/data/pl/` holds the same thing in Polish, line for line. [DESIGN](DESIGN.md#talking) has the format.

## In either language

| What went wrong | Example | So |
|---|---|---|
| The speaker changes the subject without a reason | *"The stove's out. I miss my brother. Nice boots."* | One subject to a speech. If it turns, a word has to turn it: *that reminds me*, *anyway*, or a stage direction. |
| The answer isn't an answer | You: *"You must be tired."* They: *"Fish are early this year."* | Read each reply straight after the choice that earns it, on its own. |
| They know something they can't know yet | Sable's star before it was found; Isolde's name before the Tidal Flame | Guard it with a tag (`f.lantern_lit`, `{flag}`), or leave it out. |
| They talk about somebody who hasn't moved in, or about you as a stranger in year three | *"The new postman's nice."* in winter | Neighbours who arrive later are checked by a test. For the rest, use `y1`, `y3` and friendship (`a`, `b`, `c`). |
| The line is clever and means nothing | *"Time's a hinge, if you let it."* | Say it to somebody across a table. If they'd ask "what do you mean?", write what you mean. |
| Everybody makes the same joke in the same shape | *"It isn't a boat. It's an argument that floats."* | One such line to a person, at most. Most people just say things. |
| It contradicts the story | Alder was the ninth out of the mine in one place and the seventeenth in another | The facts are in the [story map](wiki/threads.md). Numbers, dates, and who was where on the Night: search for them first. |
| Two families share a name, or two people a first name | | Search `name=` in `npcs*.txt` and the strangers in `event.rs`. |
| "Village" | Wickmere is a small **town** | *Town* in English, *miasteczko* in Polish. |
| A place by compass point | *"the bench to the north"* after the map moved | Name the thing it stands by. |

People are allowed to be brief. A line over 340 characters doesn't fit the box, and a test stops it; most good ones are under 160.

**Never** make not talking to somebody cost anything, and never make one answer the wrong one.

## Polish

A translation is a Polish person saying what the English person meant. Translate the meaning of a whole speech, not the sentences one after another.

### Idioms and English bones

| English | Wrong | Right |
|---|---|---|
| You're not made of sugar | *Nie jesteś zrobiony z cukru* | *Z cukru to ty nie jesteś* |
| I've seen worse | *Widziałem gorsze* (on its own) | *Bywało gorzej* |
| Mind the step | *Miej na uwadze stopień* | *Uwaga na stopień* |
| I could use a hand | *Przydałaby mi się ręka* | *Przydałaby mi się pomoc* |
| That's a start | *To jest początek* | *Dobre i to* |
| You walk like somebody who knows where he's going | *Chodzisz jak ktoś, kto wie, dokąd idzie* | *Chodzisz, jakbyś wiedział, dokąd idziesz* |
| No fuss, please | *Bez zamieszania, proszę* | *Tylko bez wzruszeń, proszę* |

- **No abstract nouns where Polish has a verb.** *Dokonałem naprawy dachu* is a form from an office; *naprawiłem dach* is a person.
- **Drop the pronoun.** *Ja myślę, że ty...* is English. *Myślę, że...*
- **Word order carries the stress.** What matters goes at the end: *Dach mi cieknie*, but *Cieknie mi dach* when the news is the roof.
- **Particles are the voice:** *no, przecież, akurat, to, ano, że, niby*. Without any, everybody sounds like a manual. With one in each sentence, everybody sounds like the same uncle.
- **Nobody says** *posiadać, dokonać, albowiem, uczynić, w chwili obecnej* unless they're Barnaby giving a speech.
- **Tense and aspect.** *Zrobiłem* and *robiłem* are different stories. English hides which one it is, so decide.
- **A dialect isn't copied, it's answered.** Nettie's dropped g's become her own turns (*Huraganom żem się postawiła*), and only hers.

### Who is speaking, and to whom

- The player may be a man or a woman: `{łeś|łaś}`, in the player's gender. Read the line aloud both ways.
- Where two people of either sex may speak a line, it's the speaker's gender: `{*łem|łam}`. Each villager's own file has a known speaker, so write it out there.
- Banter tagged `[* *]` can be said by anybody. Write it so that no verb shows a gender.
- *Pan* and *pani*: decide once for each pair, and keep it. Silas says *panno Margery*; Dot is on first names with the sea.
- **Find and replace breaks genders.** Every mass change is followed by reading every line that it touched.

### Names, numbers and repeats

- Names follow a case table at the top of `ui.txt` (`@ Silas Silasa ...`). A new neighbour needs a row.
- Names of places and powers are fixed: Szeptobór, Pomrok, Esencja, migot, Wysoka Latarnia, Zęby, Strażniczki z Dołu, tamta Noc.
- A number that the game fills in agrees with its noun: `{0} {0?dzień|dni|dni}`.
- Money is `g`, right after the number, in both languages: `200g`. Never „zł” or „korony”. In speech it can be „sztuk złota”. A test checks for „zł”.
- The player's bag is always „plecak”. „Torba” is somebody else's, like the postman's.
- An ending goes in braces only where the word stops: `przeczytał{em|am}`, never `przeczytałem{|am}`. A test checks it.
- **One English sentence has one Polish one**, everywhere. A test checks it. If two people need different words for it, change the English.
- Anything put together by the code is translated whole and filled in afterwards, never the other way round: `"Morning, {}."` has an entry, `"Morning, Greta."` has none.
- Quotes are „…”, a dash is –, and nothing ends in a space.

## What checks it

| | |
|---|---|
| `cargo test -p sim --test talk` | Lengths, tags, answers, ten chapters, a hundred things to say, and nobody introduced twice or mentioned before they've come |
| `cargo test -p sim --test polish` | One translation to a sentence; no open braces; **every sentence in the code has an entry**; and eight days of eavesdropping in the square and the inn, where nothing may be in English |
| `harness polish` | Draws every scene in Polish and lists what is still English |
| `harness live --polish` | Plays for weeks in Polish and lists every string that went by in English |

They can't tell whether a line is any good. So, before committing:

1. Read it aloud, with the line before it and the line after it.
2. Cover the English, and read the Polish as if it were the original.
3. Read it once as a man and once as a woman.
4. Ask what this person wants at this moment. If the answer is "to be charming", start again.
5. Look for the same joke, opening or comparison in the rest of their file.
