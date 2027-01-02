#!/usr/bin/env python3
"""plants539.py CLONE: two defects under WORLD-539, on top of ../inspect/plants.patch; INSPECT_PLANT names the one that is on.
N539a: a request is refused only where one leg is late and the other in time. N539b: the records are judged before the target."""
import sys
def rep(p, o, n):
    p = sys.argv[1] + '/gym/card-year/src/world/' + p; s = open(p).read(); assert s.count(o) == 1, o; open(p, 'w').write(s.replace(o, n))
rep('mutate/targets.rs', '!crate::world::ip("X60") && self.answer_ms(first) != self.answer_ms(first + 1) {',
    '''!crate::world::ip("X60") && self.answer_ms(first) != self.answer_ms(first + 1)
                    && !(crate::world::ip("N539a") && self.params.rules.standin().is_some_and(|s| (self.answer_ms(first) > s.standin_timer_ms) == (self.answer_ms(first + 1) > s.standin_timer_ms))) {''')
rep('mutate.rs', '    match inspect_target(dir, &|found| is_requested(&base, &request, found))? {',
    '    if crate::world::ip("N539b") {\n        targets::Index::new(&stream, &base.params)?;\n    }\n    match inspect_target(dir, &|found| is_requested(&base, &request, found))? {')
