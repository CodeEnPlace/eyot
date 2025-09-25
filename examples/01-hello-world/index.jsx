import React from "react";
import { renderToPipeableStream } from "react-dom/server";
import { Counter, Clock } from "./target/dineamik/server.jsx";
import express from "express";

async function SubComp() {
  const x = await new Promise((done) => setTimeout(done, 1000, "chungus"));

  return <div>this was async {x}</div>;
}

function App() {
  return (
    <div>
      <h1>Hello, this rendered on the server</h1>
      <Counter />
      <SubComp />
      <Clock />
    </div>
  );
}

express()
  .use("/dineamik", express.static("./target/dineamik/client"))
  .use("/app", (request, response) => {
    const { pipe } = renderToPipeableStream(<App />, {
      onShellReady() {
        response.setHeader("content-type", "text/html");
        pipe(response);
      },
    });
  })
  .listen(3333);
