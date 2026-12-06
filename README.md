# Ice
[Ice](https://gameofthrones.fandom.com/wiki/Ice) is a lightweight command line utility to help with simple problems encountered while playing CTFs. <br />
Extracted from [graveyard](https://github.com/tamton-aquib/graveyard)

NOTE: Most of the functions can autodetect if its encode or decode.

---

### Includes
68 subcommands, most with short aliases. Run `ice -h` for the full grouped list.

- **Auto-detect**: `magic` tries every decoder recursively and ranks the results
- **Base**: binary, octal, hex, base32, base45, base58, base62, base64, base85
- **Ciphers**: caesar, rot13, rot18, rot47, vigenere, atbash, a1z26, ascii, bacon, morse, railfence, playfair, affine, bifid, substitution, keyboard shift, DNA
- **XOR**: single byte (string or hex), string vs string, hex vs hex, repeating key with keysize detection (`kxs`)
- **Hashing**: md5, sha1, sha256, sha512 (strings, files or stdin), `hashid` to guess a hash type
- **Analysis**: frequency, entropy, filetype (magic bytes), strings, hexdump, binary search
- **Extracting**: emails, phone numbers, ipv4, MAC addresses, flags (`flag{...}`)
- **Formatting**: lower, upper, title, capitalize, case (snake/kebab/camel/pascal), trim, count, reverse, length, sort, uniq, remove whitespace
- **Utilities**: URL encode/decode, JWT decode, JSON pretty-print/minify, unix epoch conversion, factordb lookup
- **Extras**: colored output (respects `NO_COLOR`), `ice man` man page, shell completions, typo suggestions
- check [todo.norg](https://github.com/tamton-aquib/ice/blob/main/todo.norg) for what's planned

---

### Installation

##### From AUR
```sh
yay -S ice-bin
```

##### From crates.io (needs Rust 1.88+)
```bash
cargo install ice
```

##### From source
```bash
cargo install --git https://github.com/tamton-aquib/ice.git
```

#### From releases
- Go to [releases](https://github.com/tamton-aquib/ice/releases/) and download the appropriate file.
- extract the archive and you get a binary.
- `chmod +x ice` to make it executable.
- move it to one of the PATHS (usually ~/.local/bin/)

#### Shell completions and man page
```bash
ice completion fish > ~/.config/fish/completions/ice.fish   # or bash, zsh, elvish, powershell
ice man > ~/.local/share/man/man1/ice.1
```

---

### Usage examples
```bash
ice b64 "example string"        # encodes the string
ice b64 ZXhhbXBsZSBzdHJpbmc=    # decodes the string (autodetect)

ice morse "example"
ice morse ". _.._ ._ __ .__. ._.. ."  # autodetect

# don't know the encoding? let magic figure out the layers
ice magic NzM3OTZlNzQ3YjdhNmU3NDc2NzA1ZjZhNjI2NTc4NjY3ZA==
# [19.9] b64 -> hex -> rot13
# flag{magic_works}

ice caesar "uryyb"              # bruteforce all 26 shifts
ice kxs <hex>                   # repeating-key xor: guesses keysize and key
ice hashid 5eb63bbbe01eeed093cb22bb8f5acdc3   # MD5
ice epoch 1700000000            # 2023-11-14 22:13:20 UTC

# reads from stdin too, including binary data
echo "aGVsbG8=" | ice b64
cat challenge.bin | ice strings -n 8
cat challenge.bin | ice xxd --length 64

# typos get suggestions
ice ceasar foo                  # Did you mean: caesar
```

Arguments that are existing file paths are read as files by the hashing, analysis and extract commands.


### Todo:
moved to [todo.norg](https://github.com/tamton-aquib/ice/blob/main/todo.norg)
