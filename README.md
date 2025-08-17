# rp

Recursive find-and-replace.

```
$ rp
Usage: rp <find> <replace> <directory>
```

Built by Claude with the following prompt:

> I'd like you to produce a little CLI crate in Rust.  It should do a recursive find-and-replace, replacing one string with another.  The executable, to be called rp, should take three arguments: the string to find, the string to replace it with, and the directory to search in.
>
> Keep things simple.  There should not be any production dependencies.  Don't attempt any clever tricks.  Ensure full test coverage.

The first version worked but had a race condition in the tests; 

Full transcript [here](https://claude.ai/share/640acafb-1217-4de9-a40c-78dd875bab43).
