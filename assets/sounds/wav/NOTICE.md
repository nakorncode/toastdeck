# AOSP notification tones, converted to WAV

The notification tones of the Android Open Source Project, converted from OGG Vorbis to 16-bit
mono PCM WAV (44.1 kHz) so that Windows can play them with `PlaySoundW`. The stereo originals were
mixed down to mono. The conversion is the only change.

- Not converted: Antares, Betelgeuse, Lalande, Shaula and Tejat, which carry the same audio as
  Acrux, Bellatrix, Cobalt, Io and Deneb
- Originals: `../aosp/`, one `.ogg` for each `aosp-<name>.wav` here, copied unchanged from
  `platform/frameworks/base`, folder `data/sounds/notifications/ogg`
- Licence: Apache License 2.0, full text in `../aosp/LICENSE-APACHE-2.0.txt`
- Attribution: this product includes software developed as part of The Android Open Source
  Project (http://source.android.com). Android Code, Copyright 2005-2008 The Android Open
  Source Project.

Keep this file and the licence text with the sounds in every source and binary distribution.
