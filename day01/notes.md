Good warm up problem. Had to refamiliarize with Rust, as I imagine will happen more and more.

I just calculated the counts and then iterated through them to get the biggest and smallest three, for parts one and two, respectively.

Couple efficiencies I added: since the IDs are under a 1000, I used a vector for all counts rather than a hashmap. For just 2000 IDs, probably doesn't make much of a difference. And instead of just sorting the counts at the end, I iterated and kept track of the biggest/smallest three in its own array. Simple enough and kept it linear timeeee
