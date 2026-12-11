# CD-Text, ISRC and UPC/EAN

## CD-Text

Each CD has album fields and each track has track fields. The fields are title, performer, songwriter, composer, arranger and message. The inspector also has genre (with an optional description), language, character set, year, master ID and cover picture.

- Titles and performers show in the table. Songwriter, composer, arranger and message are available as columns.
- Copy text to the tracks below, and shift CD-Text and ISRC up or down by one track, from the table's context menu. The ISRC moves with the text.
- A warning appears if the album title or any track title is empty.
- Year and cover picture are written into file tags on export. They are not part of CD-Text. The master ID goes into the DDP identifier.
- To set the cover picture, drop a JPEG or PNG on the cover picture area in the inspector, or choose File, Set Cover Picture, or press Choose in the inspector. With several CDs, drop it on the CD you mean.
- The inspector also has File tags, for the extra tags written into exported files. See [Tags](./exports#tags).

## Language and character set

CD-Text has two character sets.

- Latin-1 (ISO 8859-1) is the default. It holds characters 0x20 to 0x7E and 0xA0 to 0xFF.
- Japanese (MS-JIS) is Shift-JIS as used on Japanese CDs. Choosing it changes the language to Japanese if it was English.

In MS-JIS every character takes two bytes. Latin letters and digits are stored as their full-width forms, so the CD-Text space holds about half as many characters. Half-width katakana cannot be used.

A character the set cannot hold turns the field red and raises an error that names the field. Fix it or switch the character set.

The language list holds English, German, Spanish, French, Italian, Dutch, Swedish and Japanese.

New projects start with the language and character set in Settings, New projects, Disc (English and Latin-1 by default). Make these the defaults in Project Settings copies the open project's CD-Text language and character set there too.

## ISRC

- Type an ISRC in the ISRC column. Wyvern DDP removes dashes and spaces and converts it to capitals.
- The format is two letters for the country, three letters or digits for the registrant, two digits for the year, and five digits for the designation.
- Right-click an ISRC cell and choose Fill ISRCs down, counting up. This fills the tracks below by adding one to the designation code each time. It stops with an error if the code would pass 99999.
- Duplicate ISRCs raise a warning.

## UPC/EAN

- Type the UPC/EAN into the album row of the track table. The row is marked CD and the field is in the ISRC column.
- UPC-A (12 digits) and EAN-13 (13 digits) are accepted. A UPC-A is stored as an EAN-13 with a leading zero.
- The check digit is verified. The error message tells you what it should be.
- File, Project Settings, DDP and PQ sheet has Repeat the UPC/EAN on every PQ entry, which is on by default.
