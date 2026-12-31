# The phone data

`plans.txt` holds how each country writes its phone numbers. `apps/desktop/scripts/generate-phone-fixtures.ts` writes it from the metadata of [libphonenumber-js](https://gitlab.com/catamphetamine/libphonenumber-js) and leaves out what the app does not use.

- libphonenumber-js, and the rules that `src/field/phone.rs` follows: MIT, in `LICENSE.txt`.
- The metadata, from Google's [libphonenumber](https://github.com/google/libphonenumber): Apache License 2.0, in `LICENSE.Apache.txt`.
