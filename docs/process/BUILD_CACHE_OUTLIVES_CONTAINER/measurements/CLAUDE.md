- `sh kept-caches.sh`, run in the container from anywhere, prints a line a cache: mounted or not, its folder in the main checkout there or
  not, its files, and those older than the container, by `/run/.containerenv`, which is written when a container is created.
- The bounds: files are counted four folders deep, so the counts are a sample and not the cache's size. A build made again since the
  container began counts as new, so a small number of older files still shows the cache was kept; none at all shows that it was not, or
  that every file has been written again since.
