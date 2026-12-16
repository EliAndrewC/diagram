- `make guard-log GUARD=builder-confine` and `make guard-log GUARD=spec-commit` - each guard's firings read from the event
  logs, counted by event and case, whole and over the span of the last 50 landed tasks (`git log main`'s tick subjects).
