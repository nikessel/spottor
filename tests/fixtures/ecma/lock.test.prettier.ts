import { acquire } from "./lock";

describe("Lock", () => {
  it("acquires twice", async () => {
    await acquire("a");
    await acquire("b");
  });
  it.skip("releases", () => {});
  describe.each([1, 2])("with %i", (n) => {
    test(`handles ${n}`, () => {});
  });
});

test.each([[1, 2]])("adds %i", (a, b) => {});

function helper() {
  return 1;
}
