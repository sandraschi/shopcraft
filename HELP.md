# ShopCraft Help

ShopCraft is one app for eight kinds of shop: retail, web, Amazon, subscription, digital,
wholesale, ticket and rental. Each mode keeps its own SQLite file; everything works offline.

## Get Started

### First steps

1. **Start the window** (`cargo run -p shopcraft-app`, or `start.bat`).
2. **Pick a shop** with Shop > Mode; the sidebar shows that shop's sections.
3. **Seed demo data** on the Stats page of the shop.
4. **Sell something**: Register in retail, Order in web, Subscribe, Buy and so on per mode.
5. **Look at Sales**, the last sidebar item on every shop: one bar per day.

## Functions

- **Retail**: register, split tender, storno, shift with Z-Bon, opening hours, calendar, roster.
- **Web**: catalog, promotions, shipping zones, orders, an HTML storefront with photos.
- **Amazon**: unit economics and a local Buy Box price clamp (no Amazon API).
- **Subscription**: cadence, skip, pause, swap, stored IBAN and mandate reference.
- **Digital**: licence keys unique per order, VAT rate per country at checkout.
- **Wholesale**: minimum order, pack size, tier discounts, reverse-charge quotes.
- **Ticket**: capacity, check-in, refund. **Rental**: overlap check, checkout, late fees.
- **Sales over time** for every shop.

## Usage (GUI, CLI & MCP)

### In the window

Shop > Mode switches the shop; Shop > Open webshop opens the storefront in the browser. The
README table "Desktop window" lists the sidebar sections of each shop.

### CLI

```powershell
shopcraft --mode retail seed
shopcraft --mode wholesale status
shopcraft --mode digital tool digital_catalog
```

`--db` is a directory (default `shopcraft-data`); the window uses `%LOCALAPPDATA%\shopcraft`.

### MCP

`shopcraft mcp` exposes every mode on one stdio server: `shop_*` (also answering as `retail_*`),
`webshop_*`, `sub_*`, `wholesale_quote`, `amazon_reprice` and the rest.

## Tips & Tricks

- Install the standard week under Retail Hours, then add closed and short days in Calendar.
- Seed demo items once per shop; shops do not share a catalog, stock or customers.
- Deactivate a roster entry instead of deleting it.
- Read Sales with the shop's own rule in mind (for example storno counts as negative in retail).
- Use StockCraft for real stock and reordering; ShopCraft does not buy from suppliers.

## Common Pitfalls & Safety

- **Not a certified cash register.** Nothing in this repo says the retail till meets the Austrian
  Registrierkassenpflicht (RKSV); check before using it for cash sales. There is no signature
  creation device, so receipts carry no RKSV signature and print "KEIN RKSV-BELEG - Demo, ohne
  Signatur" instead.
- **Each shop counts its own stock.** A sale changes that mode's quantity; the warehouse moves
  only when StockCraft drains its inbox.
- **Browser checkout does not create an order yet**; the storefront only shows the catalog.
- **No SEPA file is written** for subscriptions yet, and **no OSS VAT return is filed**.
- **IBANs** of subscribers are stored locally; protect the data folder.
- **Every mode is offline**: no live payment, carrier or marketplace connection.
- **The old single-file `shopcraft.db` is not migrated.**

## Planned Extensions

Marked Planned in the README feature matrix (as of 2026-12-13):

- SEPA `pain.008` files for subscriptions.
- EU VAT OSS return filing.
- Browser checkout that writes an order into the desk.
- A chat panel in the window.
- Live payment, carrier and marketplace connectors.

## Other Crafts

- **StockCraft** receives retail sales and returns (`channel.sale_committed`,
  `channel.return_restocked`) and moves warehouse stock; web reservations are acknowledged
  without change.
- **BillCraft** turns paid orders, tickets and wholesale invoices into invoices.
- **SMBCraft** watches these events and can start workflows on them.
- The separate shop crafts (webshop, amazonshop, subshop, digitalshop, wholesale, ticketshop,
  rentalshop) were merged into ShopCraft in 2026-11.
