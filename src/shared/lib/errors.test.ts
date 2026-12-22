import { describe, expect, it } from "vitest";

import { friendlyError } from "./errors";

describe("friendlyError", () => {
  it("maps authentication failures to a credentials message", () => {
    expect(friendlyError("401 Unauthorized")).toBe("Correo o contraseña incorrectos.");
    expect(friendlyError(new Error("bad credentials"))).toBe("Correo o contraseña incorrectos.");
  });

  it("maps a missing API base URL", () => {
    expect(friendlyError("API base URL is not configured")).toBe(
      "Configura la URL de la API en Ajustes.",
    );
  });

  it("maps network failures", () => {
    expect(friendlyError("error sending request for url (os error 11001)")).toBe(
      "No hay conexión con la API. Revisa la URL y tu red.",
    );
  });

  it("strips known Rust prefixes", () => {
    expect(friendlyError("not found: no source found")).toBe("no source found");
  });

  it("falls back for empty input", () => {
    expect(friendlyError("")).toBe("Ocurrió un error inesperado.");
  });
});
