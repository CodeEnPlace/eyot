import React from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { Counter } from "./generated/components.tsx";
console.log(renderToStaticMarkup(<Counter startAt={7} />));
