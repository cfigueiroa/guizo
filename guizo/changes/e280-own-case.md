### Fixed

- AnTT no longer forgets an operator that is hidden, covered further down or refused by a program that uses the checker: a text that such an operator would read is refused, and not read in another way. It also refuses a covered constructor's name as a variable of a pattern, and a plug-in's bracket beside an operator with the same sign. This is one case of fault E280 of the record of soundness, and the class stays open. By manelsen, of Open Rattle.
