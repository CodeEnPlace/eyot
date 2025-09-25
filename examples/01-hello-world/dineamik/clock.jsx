import React from "react";

export function Clock() {
  const [state, setState] = React.useState(null);

  React.useEffect(() => {
    const id = setInterval(() => setState(() => new Date()), 1000);
    () => clearInterval(id);
  }, []);

  return <div>{(state ?? "null").toString()}</div>;
}
