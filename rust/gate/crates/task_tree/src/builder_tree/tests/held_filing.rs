// A held filing's own merges refuse no handout. While a spec draft is held back, each `make file-staged` gives `staging` a
// one-parent copy of the filing less the held directory and moves the clone to its own commit merged with that copy (the land
// crate's `held::kept`). So `staging..HEAD` grows by two commits each time though `staging` holds both changes. The handout
// therefore counts by content ([`crate::lacked`]), the draft still left out.

mod e2e;
