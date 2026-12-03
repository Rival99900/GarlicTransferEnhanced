# GarlicTransfer 0.4.20 CMP rebase

Prepared December 3, 2026.

The uploaded Decrypted Export Fix source has been rebased onto the latest
`SkillerCMP/GarlicTransfer` main revision checked for this package. The original
CMP additions were replayed as one snapshot commit because the uploaded ZIP did
not contain their individual Git commits. The rebase completed without conflicts.

| Item | Revision |
| --- | --- |
| Repository | https://github.com/SkillerCMP/GarlicTransfer |
| Original CMP base | `5e9b61a6fff60efcc52ca72a82d821ad6abbb402` |
| New main base | `44126f8eb4167804335894c8558e6e6302daed0f` |
| Upstream commits incorporated | 7 |
| Application version | `0.4.20`, unchanged |

## Included changes

- Retains every file from the uploaded CMP source, including the current-workspace
  decrypted ZIP export fix, account prompt and Finish-session fixes, folder-based
  storage, LocalFolder, PS4 support in the local worker, game Actions, saved
  accounts, privacy mode, editor, skins and earlier cleanup.
- Incorporates upstream Linux network status and its UI availability changes.
- Includes the upstream Android port and Android release/build workflow unchanged.
  The Android application is separate; the CMP desktop additions have not been
  ported to Android.
- Updates `build.bat` to run the current `tests/*.test.cjs` suite. The previous
  command named `tests/account_id.test.cjs`, which does not exist in this source.
- Restores upstream executable permissions for the Linux post-install script and
  the existing oracle payload, which were lost while extracting the uploaded ZIP.
- Updates the source identification in `README-CMP.txt`. Its older validation and
  distribution descriptions describe the previous build; this report records the
  checks and contents of this source-only package.

## Validation

Checks ran on Linux with Node 24.22.3 and Python 3.12.16. Node dependencies were
installed from the unchanged package lock using `npm ci --include=dev
--ignore-scripts`. Python dependencies came from `requirements.txt` in a clean
virtual environment, including cryptography 44.0.3 and psutil 7.2.2.

| Check | Result |
| --- | --- |
| `npm run check` | Passed |
| `node --test tests/*.test.cjs` | 1,307 passed, 3 skipped, 0 failed |
| `python -m unittest discover -s tests -p 'test_*.py'` | 331 passed |
| `python -m unittest discover -s poc/local_worker/tests -p 'test_*.py'` | 14 passed |
| Diff whitespace checks | Passed |
| Uploaded-file inventory | All 364 original files retained |
| Original snapshot versus rebased snapshot | Git range-diff reports the additions as unchanged |
| Android source, release workflow, Linux network module and new Linux tests | Byte-for-byte identical to the new upstream base |
| Local worker binary and its 48 recorded source hashes | Match the bundled build metadata |

The three skipped Node checks need PowerShell, which was unavailable. Windows
network operations, a Windows installer build, Android builds and live PS5
transfers were not run for this rebase. The existing local worker binary is
unchanged. The Python suite also exercises native platform, SFO and shutdown
checks; those are included in the 331-test result above.

## Source package

The ZIP contains the complete combined source, existing payload binaries, build
files, tests and these notes. It excludes installed dependencies, caches, local
settings, generated build output and Git working-copy metadata.

For desktop development, install the existing dependencies and run the checks:

```sh
npm ci
python -m pip install -r requirements.txt
npm run check
node --test tests/*.test.cjs
python -m unittest discover -s tests -p 'test_*.py'
```

On Windows, `build.bat` runs the normal installer build; `build.bat embed` also
prepares the bundled Python runtime. Android retains its upstream build
instructions in `android/README.md`.

No changes were pushed to GitHub.
