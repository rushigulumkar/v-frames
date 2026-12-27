---
name: voiceover
description: "Make a voiceover from a script with the voices on this computer: Hinglish, Hindi, Marathi, English and more. Use when a video needs a voice, a script has no recording, or a line must be spoken again."
---

# Voiceover from a script

Category: Audio & Sound Design

## Goal

Every line is spoken clearly, in the person's language, and sits on the picture it belongs to.

## When to use it

- A script is approved and nobody has recorded it.
- One line changed, or a word came out wrong.
- People say: use Charvi, make the voiceover, Hindi voice, Hinglish voice, Marathi voice, read my script, AI voice, narration.

## Look first

1. `get_project`: which lines are already on the voice track? Don't make those again.
2. The brief and their taste: a voice they chose before is the voice for this video too.
3. Is the script approved? If not, show it first. Never change its meaning.

## Steps

1. You make the voice yourself with `make_voiceover`. The person doesn't have to use the Voice panel. An older answer in the chat about missing voices may be out of date: the list in the tool is right.
2. Choose one voice for the whole video. Its name is the person and the language, such as `charvi_hinglish`, `charvi_hindi` or `charvi_marathi`.
3. Write Hindi and Marathi words in their own letters and English words in English letters: "आपका brand सबसे अलग दिखेगा". A script in English letters is written that way first, with the same words.
4. Make each scene's line as its own voiceover, one after the other. Then one can be replaced without the others.
5. Put each on the timeline with the recipe `place`, with its `item` and the `time` where its scene starts.
6. A line longer than its scene: tell the person, and suggest fewer words or a longer scene. Speeding speech up by more than a tenth sounds rushed.
7. Turn the music down under the voice (F76), then set the loudness (F82).

## Starting values

| Voice | Sounds like | Fits |
|---|---|---|
| `charvi_hinglish` | Young woman, energetic | Reels, ads, brands |
| `ahana_hinglish` | Young woman, bright | Tips, daily life |
| `vaidehi_hindi` | Woman, calm | Health, explanations |
| `jahnavi_marathi` | Woman, warm | Welcome, thanks |
| `malini_hindi` | Older woman, narrator | Stories, history |
| `satvik_hinglish` | Young man, warm | Product demos |
| `nakul_hinglish` | Young man, bright | Offers, sport |
| `siddhant_hindi` | Man, professional | Business, law |
| `anirban_hindi` | Man, narrator | Documentaries |
| `vasant_marathi` | Older man, narrator | Tradition |

All ten speak all three languages: change the end of the name. About 2.5 words a second. The first line takes about 45 seconds, because the model has to load, and the next ones a few seconds each.

## What separates good from poor

- Short sentences. A comma is a small pause, "..." a longer one.
- One idea for each line, so that the picture can follow.
- Prices and dates may stay as numbers: ₹1,499 is read correctly most of the time.
- A name that comes out wrong is written as it sounds, only in the text for the voice.

## Check

- `listen` to each line: length, silence at the ends, level.
- `speech_to_text` helps to find missing words, but it is often wrong with Hinglish. Don't reject a line for its spelling alone.
- Ask the person to listen to every price, date and name. You can't hear them.

## Limits today

- No voice is made during an export, and no export while a voice is made.
- The voices can't be told to whisper or shout, and can't copy the person's own voice yet.
- If the tool says that the voices aren't on this computer, only the person can download them: Editor, Voice, choose the language, Download the Indian voices.

## Done when

Every line of the script is on the voice track at its scene, in one voice, and the person has heard them all.

## Related skills

- [F96 Rights and details](../f96-rights-and-details/SKILL.md): an AI voice may need a label
- [F76 Ducking](../f76-ducking/SKILL.md)
- [F82 Loudness](../f82-loudness/SKILL.md)
- [F85 Dead air](../f85-dead-air/SKILL.md)
- [F36 Captions](../f36-captions/SKILL.md)
- [Explainer video](../explainer-video/SKILL.md)
- [Design themes](../themes/SKILL.md)
