import React from "react";
import { renderToPipeableStream } from "react-dom/server";
import { HeadPrelude, Counter, Clock } from "./target/dineamik/server.jsx";
import express from "express";

async function SubComp({ children }) {
  const startAt = await new Promise((done) =>
    setTimeout(done, 100, (Math.random() * 100) | 0),
  );

  return <div>this was async {children(startAt)}</div>;
}

function App() {
  return (
    <html>
      <head>
        <HeadPrelude />
      </head>
      <body>
        <div>
          <h1>Hello, this rendered on the server</h1>
          <SubComp>
            {(startAt) => (
              <>
                <Counter startAt={startAt} />
                <Clock />
              </>
            )}
          </SubComp>
        </div>
      </body>
    </html>
  );
}

const PORT = "3333";

express()
  .use("/dineamik", express.static("./target/dineamik/client"))
  .use("/app", (request, response) => {
    const { pipe } = renderToPipeableStream(<App />, {
      onShellReady() {
        response.setHeader("Content-Type", "text/html;charset=utf-8");
        pipe(response);
      },
    });
  })
  .listen(PORT, () =>
    console.log("started server on", `http://localhost:${PORT}`),
  );
