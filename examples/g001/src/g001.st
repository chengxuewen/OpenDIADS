(* g001 -- the contract's worked example.
   v1 CMP sets only the zero flag, so the loop is an equality test. *)
i := 5;
while i <> 0 do
    i := i - 1;
end_while;
S[0] := i;
