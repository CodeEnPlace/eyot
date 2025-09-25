import React from "react";
import { renderToPipeableStream } from "react-dom/server";
import { Counter, Clock } from "./target/dineamik/server.jsx";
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
