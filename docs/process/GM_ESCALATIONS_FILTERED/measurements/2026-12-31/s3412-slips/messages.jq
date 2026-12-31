# lists the coordinating session's final messages with whether the GM wrote in the turn
def human: (if .type=="user" then .origin.kind else .attachment.origin.kind? end)=="human";
foreach (inputs|select(type=="object")) as $r ({gm:false,out:null};
 (if .out then .gm=false else . end) | .out=null |
 if ($r|human) then .gm=true
 elif $r.type=="assistant" and ($r.isSidechain|not) and $r.message.stop_reason=="end_turn" then
  ([$r.message.content[]?|select(.type=="text").text]|join("\n")) as $t |
  if ($t|test("\\S")) then .out={ts:$r.timestamp,gm:.gm,t:$t} else . end
 else . end; .out//empty)
