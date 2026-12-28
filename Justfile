# Format files using rustfmt & alejandra
format:
  fd -e rs -x rustfmt {}
  alejandra .
