import React from "react";

export function Counter({ startAt }) {
  const [state, setState] = React.useState(startAt);

  return (
    <div className="1">
      <button onClick={(_) => setState((x) => x + 1)}>Inc</button>
      <button onClick={(_) => setState((x) => x - 1)}>Dec</button>
      <div>counter: {state}</div>
    </div>
  );
}
