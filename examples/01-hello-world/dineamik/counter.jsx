import React from "react";

export function Counter() {
  const [state, setState] = React.useState(0);

  return (
    <div className="1">
      <button className="2" onClick={(_) => setState((x) => x + 1)}>
        Inc
      </button>
      <button onClick={(_) => setState((x) => x - 1)}>Dec</button>
      <div> counter: {state} </div>
    </div>
  );
}
