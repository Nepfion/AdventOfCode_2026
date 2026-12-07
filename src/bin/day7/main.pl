:- use_module(library(clpq)).
:- use_module(library(assoc)).
:- use_module(library(readutil)).
:- use_module(library(apply)).

insert_point(Name, Map0, Map, Point) :-
    (   get_assoc(Name, Map0, Point)
    ->  Map = Map0
    ;   Point = point(_, _),
        put_assoc(Name, Map0, Point, Map)
    ).

parse_coord(Text, X, Y) :-
    split_string(Text, ",", "", [SX, SY]),
    parse_number(SX, X),
    parse_number(SY, Y).

parse_number(Text, Number) :-
    (   string_concat("+", Rest, Text)
    ->  number_string(Number, Rest)
    ;   number_string(Number, Text)
    ).

constraint([Name, "is", "at", Coord], M0, M) :-
    parse_coord(Coord, PX, PY),
    insert_point(Name, M0, M, point(X, Y)),
    { X = PX, Y = PY }.

constraint([Name, "is", "between", First, "and", Second], M0, M) :-
    insert_point(Name, M0, M1, point(X, Y)),
    insert_point(First, M1, M2, point(AX, AY)),
    insert_point(Second, M2, M, point(BX, BY)),
    { 2*X = AX + BX,
      2*Y = AY + BY }.

constraint([Name, "is", Coord, "from", Target], M0, M) :-
    parse_coord(Coord, DX, DY),
    insert_point(Name, M0, M1, point(X, Y)),
    insert_point(Target, M1, M, point(TX, TY)),
    { X = TX + DX,
      Y = TY + DY }.

parse_line("", M, M) :- !.
parse_line(Line, M0, M) :-
    split_string(Line, " ", "", Parts),
    constraint(Parts, M0, M).

parse_file(File, Map) :-
    read_file_to_string(File, Text, []),
    split_string(Text, "\n", "", Lines),
    empty_assoc(Empty),
    foldl(parse_line, Lines, Empty, Map).

solve(Target, Point) :-
    parse_file('input.txt', Map),
    (   get_assoc(Target, Map, Point)
    ->  true
    ;   throw(error(unknown_point(Target), _))
    ).

:- solve("X", point(X, Y)),
    format('X: ~w,~w~n', [X, Y]).

:- solve("SHOVEL", point(X, Y)),
    format('SHOVEL: ~w,~w~n', [X, Y]).
:- halt.

