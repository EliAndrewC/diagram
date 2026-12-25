- `scan.sh` lists each tracked file holding a string of a known form of secret (a GitHub, Anthropic or AWS key, a private key), by name and
  never by value, then each commit of the checked-out history that added a file under a secrets file's name.
- The bounds: a secret of another form is not seen, nor one committed under another name and since deleted.
