import React from "react";

export function Clock() {
  const [state, setState] = React.useState(new Date());

  React.useEffect(() => {
    const id = setInterval(() => setState(() => new Date()), 1000);
    () => clearInterval(id);
  }, []);

  return <div>{state.toString()}</div>;
}
