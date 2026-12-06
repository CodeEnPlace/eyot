import { useId, type ComponentProps } from "react";

export const importMap = "{\"imports\":{\"react\":\"/eyot/client/runtime.js\"}}";
export function HeadPrelude() {
  return (
    <>
      <script
        type="importmap"
        dangerouslySetInnerHTML={{ __html: importMap }}
      />
    </>
  );
}
import { Counter as Eyot_Counter } from "../counter.tsx";

export function Counter(props: ComponentProps<typeof Eyot_Counter>) {
  const id = useId();

  return (
    <>
      <div id={id}>
        <Eyot_Counter {...props} />
      </div>

      <script type="module">
        {`
        import {Counter} from "/eyot/client/counter-BRUmP8KL.js";
        import { hydrateRoot, jsx } from "/eyot/client/runtime.js";
        const root = hydrateRoot(
          document.getElementById(${JSON.stringify(id)}),
          jsx(Counter, ${JSON.stringify(props)})
        );
      `}
      </script>
    </>
  );
}
