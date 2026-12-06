import React from "react";
export function Counter({ startAt }: { startAt: number }) {
  const [count] = React.useState(startAt);
  return <button>{count}</button>;
}
