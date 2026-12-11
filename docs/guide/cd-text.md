# CD-Text, ISRC and UPC/EAN

## CD-Text

Each CD has album fields and each track has track fields: title, performer, songwriter, composer, arranger and message. The inspector adds genre, language, character set, year, master ID and cover picture.

- The table's context menu copies text to the tracks below, and shifts CD-Text and ISRC up or down a track together.
- Year and cover picture go into exported file tags, not CD-Text. The master ID goes into the DDP identifier.
- Set the cover picture by dropping a JPEG or PNG on the inspector's cover area (on the right CD in a multi-CD project), pressing **Choose**, or **File > Set Cover Picture**.
- Extra export-only tags are in the inspector's **File tags**; see [Tags](./exports#tags).

## Language and character set

| Character set | Holds |
| --- | --- |
| Latin-1 (ISO 8859-1), the default | Characters 0x20 to 0x7E and 0xA0 to 0xFF |
| Japanese (MS-JIS, Shift-JIS) | Two bytes per character, so about half as much text fits. Latin letters and digits are stored full-width. No half-width katakana. Choosing it changes an English language to Japanese. |

A character the set cannot hold turns the field red and raises an error naming it.

Languages: English, German, Spanish, French, Italian, Dutch, Swedish and Japanese. New projects take the language and character set from **Wyvern DDP > Settings > New projects > Disc** (English, Latin-1). **File > Project Settings > Make these the defaults** copies the open project's choice there.

## ISRC

- Type it in the ISRC column. Dashes and spaces are removed and letters capitalised.
- Format: two letters (country), three letters or digits (registrant), two digits (year), five digits (designation).
- Right-click an ISRC cell and choose **Fill ISRCs down, counting up** to add one to the designation on each track below. It errors if it would pass 99999.
- Duplicate ISRCs raise a warning.

## UPC/EAN

- Type it in the album row (marked CD), in the ISRC column.
- UPC-A (12 digits) and EAN-13 (13 digits) are accepted; a UPC-A is stored as an EAN-13 with a leading zero.
- The check digit is verified, and the error gives the correct one.
- **File > Project Settings > DDP and PQ sheet > Repeat the UPC/EAN on every PQ entry** is on by default.
