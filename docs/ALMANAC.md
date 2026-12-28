# Almanac

Everything that grows, swims, walks or can be made in Wickmere. **Spoilers throughout.**

This file is written by `cargo run --release -p harness -- docs` from the game's own data; a test fails if it falls behind. Edit `crates/sim/data`, not this.

Contents: [Villagers](#villagers) · [Festivals](#festivals) · [Quests](#quests) · [Crops](#crops) · [Fish](#fish) · [Animals](#animals) · [Monsters](#monsters) · [Crafting](#crafting) · [Cooking](#cooking) · [Machines](#machines) · [Perks](#perks) · [Town ranks](#town-ranks) · [Upgrades and building](#upgrades-and-building)

## Villagers

36 people. ♥ marks those who can be courted.

| Name | What they do | Birthday | Loves | Can't stand |
|---|---|---|---|---|
| Maren Tallow ♥ | Boatwright & fisher | Summer 9 | Spicy Eel, Blue Lobster, Coral, Glass Float, Grilled Fish | Pufferfish, Red Cap |
| Rowan Ashby ♥ | Woodcarver | Fall 4 | Morel, Hardwood, Apple Pie, Bone Flute, Chanterelle | Clod Core |
| Sable Wren ♥ | Herbalist & stargazer | Winter 13 | Moonstone, Starpetal Fruit, Gloam Wisp, Berry Tea, Lavender | Hearth Bread |
| Toby Fennick ♥ | Baker | Spring 18 | Strawberry Cake, Golden Egg, Strawberry, Fruit Tart, Truffle Oil | Bat Wing, Bone Shard |
| Juniper Quill ♥ | Museum curator | Fall 22 | Carved Tablet, Drake Tooth, Moth Idol, Fossil Fern, Cheese Board | Ember Ash |
| Caspian Rook ♥ | Travelling bard | Summer 24 | Wine, Ruby, Silver Locket, Pepper Poppers, Cheese Board | Hay |
| Linnea Frost ♥ | Doctor | Winter 5 | Berry Tea, Snowdrop, Emerald, Winter Root, Honey | Truffle Oil |
| Emeric Stone ♥ | Blacksmith | Spring 26 | Gold Bar, Miner's Lunch, Diamond, Cinder Eel, Drake Tooth | Sugar |
| Barnaby Quill | Mayor of Wickmere | Summer 2 | Cheese Board, Wine, Truffle, Pumpkin Pie | Rusted Key |
| Hesper Quill | Eldest of the village | Winter 20 | Silver Locket, Sweet Pea, Apple Pie, Wool | Coal |
| Dot Fennick | Innkeeper of the Lantern Rest | Fall 11 | Wine, Strawberry Cake, Cheese, Large Egg | Slime Goo |
| Gus Fennick | Cook at the inn | Summer 17 | Hot Pepper, Truffle, Harbour Octopus, Spicy Eel | Down Feather |
| Pim Fennick | Professional nuisance | Spring 7 | Slime Goo, Strawberry Cake, Hazelnut, Miner's Lamp | Garden Salad |
| Mina Penhallow | General store owner | Spring 3 | Diamond, Cloth, Sunflower, Fruit Tart | Sardine |
| Oswin Penhallow | Beekeeper | Summer 28 | Honey, Lavender, Tulip, Sweet Pea | Ember Ash |
| Poppy Penhallow | Aspiring detective | Fall 8 | Rusted Key, Fruit Tart, Amethyst, Lampkeeper Coin | Red Cap |
| Bram Ashby | Carpenter | Winter 1 | Hardwood, Wine, Honeyed Yams, Farm Omelette | Sap |
| Greta Stone | Retired smith | Fall 28 | Glimmerite Bar, Wine, Miner's Lamp, Tomato Stew | Flower Pot |
| Hollis Marsh | Rancher | Summer 14 | Honeyed Yams, Goat Cheese, Corn Chowder, Apple | Bone Shard |
| Edda Marsh | Weaver | Spring 22 | Alpaca Fleece, Angora Tuft, Cloth, Strawberry Cake | Ink Squid |
| Brother Alder | Hermit of the ridge | Winter 28 | Carved Tablet, Snowdrop, Morning Porridge, Mushroom Risotto | Bouquet |
| Nettie Crabbe | Retired sea captain | Fall 19 | Harbour Chowder, Blue Lobster, Glass Float, Wine, Moonlit Ray | Pufferfish |
| Vesper | Lantern-moth spirit | Spring 1 | Lanternbloom, Moth Dust, Honey, Moonstone | Wool |
| Zephyrine | Travelling merchant | Fall 1 | Glimmerite Bar, Moonstone, Golden Egg, Starlight Jelly | Clay |
| Isolde Vane | The other Lampkeeper | Winter 1 | Silver Locket, Miner's Lamp, Turnip, Turnip Soup | Bat Wing |
| Ottilie Crane | Harbourmaster & chandler | Spring 11 | Harbour Chowder, Skipjack, Iron Bar, Honeyed Yams | Slime Goo |
| Jory Crane | Deckhand | Summer 20 | Grilled Fish, Honeymelon, Glass Float, Pepper Poppers | Red Cap |
| Wren Halloway | Tea room & bookshop | Fall 14 | Berry Tea, Fruit Tart, Lavender | Ink Squid |
| Percival Thorne | Schoolteacher | Winter 9 | Apple, Apple Pie, Fossil Fern, Berry Tea | Pufferfish |
| Bettany Rudd | Net-maker | Summer 6 | Sardine, Vegetable Medley, Cloth, Spiral Shell | Ember Ash |
| Cass Rudd | Fisher | Winter 22 | Hot Cocoa, Pumpkin Soup, Hardwood, Rosy Bream | Bat Wing |
| Finn Rudd | Definitely a gull | Spring 27 | Hearth Bread, Down Feather, Cave Crab Shell, Grilled Fish | Ink Squid |
| Ambrose Lind | Retired clockmaker | Fall 25 | Gold Bar, Miner's Lamp, Cheese Board, Rusted Key | Slime Goo |
| Sunniva Lind | Painter | Winter 16 | Sunflower, Sea Glass, Aquamarine, Peach | Bone Shard |
| Tamsin Reed | Keeper of the empty tower | Winter 26 | Oil, Miner's Lamp, Sunflower, Mushroom Risotto | Bat Wing |
| Nell Fell | Miller | Summer 6 | Wheat, Corn, Pumpkin Soup, Sunflower | Slime Goo |

## Festivals

| Festival | When | Hours | Host | Where |
|---|---|---|---|---|
| Sprig Festival | Spring 13 | 9 am to 3 pm | Barnaby | Wickmere Village |
| Blossom Dance | Spring 24 | 9 am to 3 pm | Mina | The Whisperwood |
| Tideglow Feast | Summer 11 | 9 am to 3 pm | Gus | Lampwater Beach |
| Drifting Lights | Summer 28 | 7 pm to 1 am | Nettie | Lampwater Beach |
| Harvest Fair | Fall 16 | 9 am to 4 pm | Barnaby | Wickmere Village |
| Hollow Night | Fall 27 | 7 pm to 1 am | Sable | Wickmere Village |
| Frostfin Derby | Winter 8 | 9 am to 3 pm | Maren | The Whisperwood |
| Starfeast | Winter 25 | 9 am to 4 pm | Hesper | Wickmere Village |

## Quests

| Quest | | What to do |
|---|---|---|
| Break Ground | Starter | Use your hoe to till six patches of soil. |
| First Rows | Starter | Plant and harvest five crops. |
| Good Neighbours | Starter | Introduce yourself to ten people in Wickmere. |
| Many Hands | Starter | Reach Town Rank 2 by shipping goods and filling requests. |
| Gone Fishing | Starter | Catch three fish. The river in town is a good start. |
| Hot Metal | Starter | Smelt a copper bar in a furnace. |
| A Better Edge | Starter | Have Emeric upgrade a tool. |
| Small Hooves | Starter | Mend the old coop east of the farmhouse, then buy an animal from Hollis. |
| Glass Cases | Starter | Donate five things to Juniper at the museum. |
| House Warming | Starter | Cook three meals in your kitchen. |
| Known by Name | Starter | Reach 4 hearts with five villagers. |
| The Rooted Flame | Story | Vesper needs an offering at the Whisperwood shrine: five turnips, a cabbage, a morel and a wild leek. The mine gate on the ridge may matter too. |
| The Tidal Flame | Story | The shrine asks for the sea: a flounder, a coral, a melon and three iron bars. |
| The Ember Flame | Story | The shrine asks for warmth: a pumpkin, three gold bars, a ruby and a jar of honey. |
| The Frost Flame | Story | The shrine asks for stillness: a snowdrop, a frost kale, a diamond and a cloth. |
| The Hundredth Floor | Story | Carry the four flames to the bottom of the Underglow. She is still holding the door. |
| Rekindling | Story | Go into Wickmere after six in the evening. Everyone is heading for the lighthouse. |
| Lamps in the Lanes | Village | New posts and wicks for the street lamps. The notice is west of the inn. |
| The Dry Fountain | Village | Stone and clay to mend the basin in the square. |
| The Dog-Eared Page | Village | Mend the roof of the old bookshop east of the square, and Wren Halloway will come back to it. |
| The Schoolhouse | Village | New slates and a stove for the school on the north street. There's a teacher waiting to come back. |
| The Net Loft | Village | A floor and a roof for the loft on the south street, so the Rudds can come home. |
| The Museum Roof | Village | Juniper is running out of buckets. The notice is by the museum steps. |
| The Chandlery | Village | Put the harbour's shop to rights, and more ships will call. |
| Gable House | Village | Open up the shuttered house at the end of the north street for the Linds. |
| A Bakery of Their Own | Village | Help raise the first new house in thirty years, on the plot north of the tea room. |
| The Bandstand | Village | A roof for the music, on the green by the south street. |
| The Farmhouse Roof | Village | Bring timber, stone and fiber to your own front wall and get the roof mended. |
| The Rotten Floor | Village | Timber and stone for the soft boards by your own front door. |
| Boarded Windows | Village | Glass and curtains, and there will be morning in the farmhouse. |
| The Cold Hearth | Village | Clear the farmhouse chimney and light the first fire in years. |
| The Old Coop | Village | Mend Odile's coop, east of the farmhouse. |
| The Old Barn | Village | Mend the big barn at the east end of the farm. |

## Crops

51 kinds.

| Crop | Season | Days | Then every | Seed | Sells for |
|---|---|---|---|---|---|
| Turnip | Spring | 4 | – | 20g | 35g |
| Potato | Spring | 6 | – | 50g | 80g |
| Cabbage | Spring | 8 | – | 85g | 150g |
| Strawberry | Spring | 8 | 4 days | 100g | 95g |
| Snap Pea | Spring | 7 | 3 days | 60g | 42g |
| Carrot | Spring | 5 | – | 32g | 55g |
| Tulip | Spring | 6 | – | 20g | 42g |
| Rhubarb | Spring | 10 | – | 115g | 210g |
| Daffodil | Spring | 5 | – | 18g | 36g |
| Tomato | Summer | 9 | 4 days | 55g | 62g |
| Corn | Summer, Fall | 12 | 4 days | 150g | 58g |
| Blueberry | Summer | 12 | 4 days | 85g | 46g |
| Hot Pepper | Summer | 5 | 3 days | 42g | 42g |
| Honeymelon | Summer | 12 | – | 85g | 250g |
| Sunflower | Summer, Fall | 8 | – | 40g | 82g |
| Wheat | Summer, Fall | 4 | – | 12g | 26g |
| Starpetal Fruit | Summer | 13 | – | 330g | 620g |
| Lavender | Summer | 7 | – | 38g | 75g |
| Garlic | Summer | 4 | – | 38g | 62g |
| Pumpkin | Fall | 13 | – | 105g | 320g |
| Eggplant | Fall | 5 | 5 days | 25g | 65g |
| Cranberry | Fall | 7 | 5 days | 230g | 78g |
| Yam | Fall | 10 | – | 62g | 165g |
| Beet | Fall | 6 | – | 24g | 105g |
| Grape | Fall | 9 | 3 days | 65g | 82g |
| Artichoke | Fall | 8 | – | 35g | 165g |
| Amaranth | Fall | 7 | – | 75g | 155g |
| Chrysanthemum | Fall | 6 | – | 45g | 90g |
| Bok Choy | Fall | 4 | – | 50g | 82g |
| Snow Pea | Winter | 7 | 3 days | 70g | 60g |
| Winter Root | Winter | 6 | – | 40g | 75g |
| Frost Kale | Winter | 7 | – | 65g | 120g |
| Snowdrop | Winter | 5 | – | 34g | 68g |
| Glass Melon | Winter | 12 | – | 130g | 290g |
| Lanternbloom | All | 12 | – | 0g | 480g |
| Radish | Spring | 3 | – | 14g | 28g |
| Butter Lettuce | Spring | 5 | – | 30g | 58g |
| Asparagus | Spring | 9 | 3 days | 120g | 54g |
| Anemone | Spring | 6 | – | 24g | 48g |
| Courgette | Summer | 7 | 3 days | 60g | 40g |
| Cucumber | Summer | 7 | 3 days | 65g | 44g |
| Raspberry | Summer | 10 | 3 days | 110g | 52g |
| Cornflower | Summer | 6 | – | 30g | 64g |
| Parsnip | Fall | 7 | – | 40g | 92g |
| Broccoli | Fall | 9 | – | 78g | 170g |
| Hops | Fall | 9 | 3 days | 80g | 48g |
| Dahlia | Fall | 8 | – | 58g | 118g |
| Red Chicory | Winter | 7 | – | 55g | 105g |
| Winter Sprouts | Winter | 10 | 5 days | 95g | 72g |
| Snowcap Berry | Winter | 9 | 4 days | 125g | 66g |
| Winter Rose | Winter | 7 | – | 46g | 96g |

## Fish

25 kinds.

| Fish | Where | Season | Hours | Weather | Difficulty | Sells for |
|---|---|---|---|---|---|---|
| Brook Minnow | river, lake | All | Any | any | 10 | 30g |
| Sunperch | river, lake | Spring, Summer | 6 am to 7 pm | sun | 20 | 45g |
| Mudcarp | lake | Spring, Summer, Fall | Any | any | 15 | 35g |
| Speckled Trout | river | Spring, Fall | 6 am to 8 pm | any | 35 | 70g |
| Redfin Salmon | river | Fall | 6 am to 7 pm | any | 50 | 95g |
| Reed Pike | lake | Summer, Winter | 8 am to 10 pm | any | 60 | 110g |
| Old Whiskers | river, lake | Spring, Fall | Any | rain | 75 | 190g |
| Lamp Eel | river, sea | Spring, Summer, Fall | 6 pm to 2 am | any | 65 | 100g |
| Lake Sturgeon | lake | Summer, Winter | 6 am to 7 pm | any | 78 | 220g |
| Bluegill | river, lake | Summer | 6 am to 8 pm | any | 28 | 50g |
| Sardine | sea | Spring, Fall, Winter | 6 am to 7 pm | any | 25 | 30g |
| Flounder | sea | Spring, Summer | 6 am to 8 pm | any | 50 | 100g |
| Skipjack | sea | Summer, Winter | 6 am to 7 pm | any | 70 | 120g |
| Rosy Bream | sea | All | Any | any | 40 | 85g |
| Ink Squid | sea | Winter | 6 pm to 2 am | any | 72 | 90g |
| Harbour Octopus | sea | Summer | 6 am to 1 pm | any | 88 | 170g |
| Pufferfish | sea | Summer | 12 pm to 4 pm | sun | 80 | 180g |
| Blue Lobster | sea | Fall, Winter | Any | any | 66 | 150g |
| Glass Icefish | river, sea | Winter | Any | any | 55 | 95g |
| Snow Trout | river, lake | Winter | Any | any | 32 | 80g |
| Blind Cavefish | mine | All | Any | any | 58 | 140g |
| Cinder Eel | lava | All | Any | any | 90 | 420g |
| Hollowfin | mine | All | Any | any | 50 | 160g |
| Moonlit Ray | sea | Spring, Summer, Fall | 8 pm to 2 am | sun | 84 | 380g |
| The Last Lampfish | mine | Fall | 6 pm to 2 am | any | 96 | 1500g |

## Animals

| Animal | Lives in | Price | Grown after | Gives | Coats |
|---|---|---|---|---|---|
| Chicken | Coop | 800g | 3 days | Egg every day | 5 |
| Duck | Coop | 1200g | 5 days | Duck Egg every 2 days | 4 |
| Rabbit | Coop | 4000g | 6 days | Angora Tuft every 4 days | 4 |
| Cow | Barn | 1500g | 5 days | Milk every day | 5 |
| Goat | Barn | 3200g | 5 days | Goat Milk every 2 days | 4 |
| Sheep | Barn | 5000g | 4 days | Wool every 3 days | 5 |
| Alpaca | Barn | 7500g | 6 days | Alpaca Fleece every 3 days | 4 |
| Pig | Barn | 9000g | 8 days | Truffle every day | 4 |

## Monsters

| Monster | Found | Health | Damage | Drops |
|---|---|---|---|---|
| Moss Slime | Floors 1–20 | 18 | 6 | Slime Goo |
| Cave Bat | Floors 1–20 | 14 | 7 | Bat Wing |
| Rock Clod | Floors 1–20 | 28 | 8 | Clod Core |
| Tide Slime | Floors 21–40 | 42 | 11 | Slime Goo |
| Lantern Crab | Floors 21–40 | 55 | 13 | Cave Crab Shell |
| Drift Jelly | Floors 21–40 | 38 | 12 | Slime Goo |
| Sporeling | Floors 41–60 | 70 | 15 | Spore Cap |
| Rootling | Floors 41–60 | 95 | 17 | Fiber |
| Deep Clod | Floors 41–60 | 110 | 19 | Clod Core |
| Ember Wisp | Floors 61–80 | 110 | 21 | Ember Ash |
| Magma Slime | Floors 61–80 | 150 | 24 | Slime Goo |
| Cinder Bat | Floors 61–80 | 105 | 22 | Bat Wing |
| Bonelamp | Floors 81–99 | 190 | 27 | Bone Shard |
| Gloamling | Floors 81–99 | 160 | 29 | Gloam Wisp |
| Pale Flit | Floors 81–99 | 140 | 26 | Gloam Wisp |
| The Gloam | Floor 100 | 1400 | 30 | Gloam Wisp |

## Crafting

| Makes | From | Learned |
|---|---|---|
| Chest | 40 Wood | From the start |
| Torch ×2 | 1 Wood, 2 Sap | From the start |
| Wood Fence ×2 | 2 Wood | From the start |
| Stone Path ×2 | 1 Stone | From the start |
| Plank Path ×2 | 1 Wood | From the start |
| Scarecrow | 30 Wood, 1 Coal, 15 Fiber | Farming 1 |
| Rich Compost ×3 | 4 Sap, 4 Fiber | Farming 1 |
| Furnace | 15 Copper Ore, 20 Stone | Mining 1 |
| Bait ×5 | 1 Slime Goo | Fishing 1 |
| Copper Sprinkler | 1 Copper Bar, 1 Iron Bar | Farming 2 |
| Bee House | 40 Wood, 8 Coal, 1 Iron Bar | Farming 3 |
| Mayo Whisk | 15 Wood, 15 Stone, 1 Copper Bar | Ranching 2 |
| Preserves Crock | 50 Wood, 40 Stone, 8 Coal | Farming 4 |
| Hand Mill | 40 Wood, 60 Stone, 2 Copper Bar | Cooking 3 |
| Cheese Press | 45 Wood, 45 Stone, 1 Copper Bar | Ranching 4 |
| Quickroot ×3 | 3 Sap, 1 Clay, 5 Fiber | Farming 3 |
| Dewkeeper ×3 | 2 Clay, 4 Fiber | Farming 4 |
| Row Sprinkler | 2 Copper Bar, 2 Clay | Farming 3 |
| Silver Sprinkler | 1 Silver Bar, 1 Iron Bar, 1 Quartz | Farming 6 |
| Loom | 60 Wood, 30 Fiber, 4 Sap | Ranching 5 |
| Keg | 30 Wood, 1 Copper Bar, 1 Iron Bar, 5 Sap | Farming 7 |
| Seed Maker | 25 Wood, 10 Coal, 1 Gold Bar | Farming 8 |
| Moonlit Compost ×3 | 1 Moth Dust, 6 Sap, 1 Bone Shard | Farming 6 |
| Spinning Sprinkler | 1 Gold Bar, 2 Iron Bar, 1 Quartz | Farming 7 |
| Compost Sprinkler | 2 Silver Bar, 2 Hardwood, 10 Rich Compost | Farming 8 |
| Glimmer Sprinkler | 1 Glimmerite Bar, 1 Gold Bar, 1 Moonstone | Farming 9 |
| Rain Tower | 2 Glimmerite Bar, 2 Gold Bar, 20 Hardwood, 1 Moonstone | Farming 10 |
| Lamp Post | 1 Iron Bar, 10 Stone, 1 Quartz | Mining 3 |
| Flower Pot | 2 Clay | From the start |
| Garden Bench | 30 Wood, 2 Hardwood | Woodcraft 3 |
| Moth Statue | 100 Stone, 1 Moonstone, 5 Moth Dust | Town rank 5 |
| Heart Treat | 1 Honey, 5 Wheat, 1 Sugar | Ranching 6 |
| Starlight Jelly | 2 Gloam Wisp, 3 Frost Berry, 1 Sugar | Combat 6 |

## Cooking

| Dish | From | Learned |
|---|---|---|
| Fried Egg | 1 Egg | From the start |
| Morning Porridge | 2 Wheat, 1 Milk | From the start |
| Turnip Soup | 2 Turnip | From the start |
| Garden Salad | 1 Wild Leek, 1 Dandelion | From the start |
| Grilled Fish | 1 any fish | From the start |
| Sashimi | 1 any fish, 1 Wild Leek | Fishing 2 |
| Hearth Bread | 1 Flour | Cooking 2 |
| Farm Omelette | 1 Egg, 1 Milk | Cooking 1 |
| Vegetable Medley | 1 Tomato, 1 Beet | Cooking 2 |
| Harbour Chowder | 2 any fish, 1 Milk, 1 Potato | Nettie at 3 hearts |
| Strawberry Cake | 3 Strawberry, 1 Flour, 1 Sugar, 1 Egg | Toby at 3 hearts |
| Rhubarb Pie | 1 Rhubarb, 1 Flour, 1 Sugar | Cooking 4 |
| Apple Pie | 2 Apple, 1 Flour, 1 Sugar | Dot at 3 hearts |
| Pumpkin Pie | 1 Pumpkin, 1 Flour, 1 Sugar | Cooking 6 |
| Pumpkin Soup | 1 Pumpkin, 1 Milk | Cooking 5 |
| Pepper Poppers | 2 Hot Pepper, 1 Cheese | Gus at 2 hearts |
| Corn Chowder | 2 Corn, 1 Milk | Cooking 3 |
| Tomato Stew | 3 Tomato, 1 Garlic | Cooking 3 |
| Fruit Tart | 2 any fruit, 1 Flour, 1 Sugar | Cooking 5 |
| Cheese Board | 1 Cheese, 1 Goat Cheese, 1 Hearth Bread | Cooking 7 |
| Mushroom Risotto | 1 Chanterelle, 1 Milk, 1 Garlic | Sable at 3 hearts |
| Miner's Lunch | 1 Hearth Bread, 1 Potato, 1 Carrot | Greta at 2 hearts |
| Spicy Eel | 1 Lamp Eel, 1 Hot Pepper | Maren at 3 hearts |
| Hot Cocoa | 1 Milk, 1 Sugar | From the start |
| Berry Tea | 3 Blueberry, 1 Lavender | Linnea at 2 hearts |
| Honeyed Yams | 2 Yam, 1 Honey | Hollis at 3 hearts |
| Garden Slaw | 1 Butter Lettuce, 2 Radish | Cooking 2 |
| Eggs and Asparagus | 2 Asparagus, 1 Egg | Cooking 4 |
| Cucumber Bites | 2 Cucumber, 1 Hearth Bread | Cooking 3 |
| Raspberry Fool | 3 Raspberry, 1 Milk, 1 Sugar | Cooking 5 |
| Roast Roots | 2 Parsnip, 1 Carrot, 1 Oil | Cooking 6 |
| Broccoli Bake | 1 Broccoli, 1 Cheese, 1 Flour | Cooking 6 |
| Winter Hash | 3 Winter Sprouts, 1 Potato | Cooking 4 |
| Starlit Supper | 1 Pumpkin, 1 Cheese, 1 any fish, 1 Lanternbloom | Cooking 9 |

## Machines

| Machine | In | Out | Takes |
|---|---|---|---|
| Furnace | 5 Copper Ore + 1 Coal | Copper Bar | 0.5 h |
| Furnace | 5 Iron Ore + 1 Coal | Iron Bar | 1.5 h |
| Furnace | 5 Silver Ore + 1 Coal | Silver Bar | 2.5 h |
| Furnace | 5 Gold Ore + 1 Coal | Gold Bar | 4.0 h |
| Furnace | 5 Glimmerite Ore + 1 Coal | Glimmerite Bar | 7.0 h |
| Furnace | 1 Sea Glass + 1 Coal | Quartz | 1.0 h |
| Cheese Press | 1 Milk | Cheese | 3.3 h |
| Cheese Press | 1 Large Milk | Cheese ×2 | 3.3 h |
| Cheese Press | 1 Goat Milk | Goat Cheese | 3.3 h |
| Mayo Whisk | 1 Egg | Mayonnaise | 3.0 h |
| Mayo Whisk | 1 Large Egg | Mayonnaise ×2 | 3.0 h |
| Mayo Whisk | 1 Duck Egg | Duck Mayonnaise | 3.0 h |
| Loom | 1 Wool | Cloth | 4.0 h |
| Loom | 1 Alpaca Fleece | Cloth | 4.0 h |
| Loom | 2 Angora Tuft | Cloth | 4.0 h |
| Hand Mill | 1 Wheat | Flour | 1.0 h |
| Hand Mill | 1 Beet | Sugar ×3 | 1.5 h |
| Hand Mill | 1 Sunflower | Oil | 2.0 h |
| Hand Mill | 1 Corn | Oil | 2.0 h |
| Hand Mill | 1 Truffle | Truffle Oil | 6.0 h |

## Perks

Bought with Essence at the Whisperwood shrine.

| Perk | Skill | Cost | What it does |
|---|---|---|---|
| Green Thumb | Farming 2 | 15 | +10% chance of gold quality crops |
| Tiller | Farming 5 | 45 | Crops and fruit sell for 10% more |
| Bounty | Farming 8 | 100 | 20% chance of an extra crop |
| Shepherd | Ranching 2 | 15 | Petting builds friendship twice as fast |
| Rancher | Ranching 5 | 45 | Animal goods sell for 20% more |
| Quick Hands | Ranching 8 | 100 | Machines work 20% faster |
| Fishmonger | Fishing 2 | 15 | Fish sell for 25% more |
| Steady Line | Fishing 5 | 45 | Fish escape more slowly |
| Lucky Hook | Fishing 8 | 100 | More treasure while fishing |
| Prospector | Mining 2 | 15 | +1 ore from every ore node |
| Spelunker | Mining 5 | 45 | Ladders appear more often |
| Metallurgist | Mining 8 | 100 | Bars sell for 30% more |
| Duelist | Combat 2 | 15 | +5 sword damage |
| Ironhide | Combat 5 | 45 | +4 defence |
| Second Wind | Combat 8 | 100 | Recover 3 health per kill |
| Lumberjack | Woodcraft 2 | 15 | Stronger chops and +3 wood per tree |
| Keen Edge | Woodcraft 5 | 45 | Critical hits three times as often |
| Deep Roots | Woodcraft 8 | 100 | 25% chance soil stays wet overnight |
| Gatherer | Foraging 2 | 15 | 25% chance to forage double |
| Strong Swimmer | Foraging 5 | 45 | Swim much faster |
| Naturalist | Foraging 8 | 100 | Forage is always gold quality |
| Gourmand | Cooking 2 | 15 | Dishes restore 20% more |
| Connoisseur | Cooking 5 | 45 | Artisan goods and dishes sell for 20% more |
| Good Company | Cooking 8 | 100 | Talking builds friendship faster |
| Attuned | Archaeology 2 | 15 | +33% Essence |
| Old Wisdom | Archaeology 5 | 45 | Crops sometimes grow an extra day |
| Lampkeeper's Mercy | Archaeology 8 | 100 | Teaches the spell Mend |

## Town ranks

| Rank | Name | Renown | What changes |
|---|---|---|---|
| 1 | Smoulder | 0 | A quiet place. |
| 2 | Spark | 60 | The mine gate can be opened. |
| 3 | Candle | 160 | Zephyrine's Saturday cart brings rarer stock. |
| 4 | Taper | 320 | Mina stocks better compost and saplings. |
| 5 | Lamp | 540 | Emeric can work gold. Silver bars for sale. |
| 6 | Lantern | 820 | Bram offers the finest upgrades. |
| 7 | Hearth | 1180 | Requests pay a quarter more. |
| 8 | Beacon | 1620 | Emeric can work glimmerite. |
| 9 | Lighthouse | 2150 | Everything ships for 5% more. |
| 10 | Daybreak | 2800 | Wickmere, as it was meant to be. |

## Upgrades and building

Emeric reworks any tool, one step at a time:

| Tier | Bars | Gold |
|---|---|---|
| 1 | 5 Copper Bar | 1500g |
| 2 | 5 Iron Bar | 4000g |
| 3 | 5 Silver Bar | 8000g |
| 4 | 5 Gold Bar | 16000g |
| 5 | 5 Glimmerite Bar | 30000g |

Mending what the storms left, on the farm in any order and in the village one job at a time:

| Job | Where | Gold | Materials | Takes | Town rank |
|---|---|---|---|---|---|
| The Farmhouse Roof | Farm | 0g | 50 Wood, 20 Stone, 15 Fiber | 1 days | 1 |
| The Rotten Floor | Village | 0g | 80 Wood, 15 Stone | 1 days | 1 |
| Boarded Windows | Village | 1000g | 40 Wood, 3 Quartz, 1 Cloth | 1 days | 1 |
| The Cold Hearth | Village | 2500g | 120 Stone, 10 Clay, 3 Iron Bar | 2 days | 1 |
| The Old Coop | Farm | 3000g | 200 Wood, 60 Stone | 2 days | 1 |
| The Old Barn | Farm | 5000g | 250 Wood, 100 Stone, 5 Copper Bar | 3 days | 1 |
| Lamps in the Lanes | Village | 0g | 30 Wood, 20 Stone, 10 Fiber | 1 days | 1 |
| The Dry Fountain | Village | 200g | 40 Stone, 5 Clay | 2 days | 1 |
| The Dog-Eared Page | Village | 600g | 80 Wood, 30 Stone, 20 Fiber | 3 days | 2 |
| The Schoolhouse | Village | 1000g | 90 Wood, 60 Stone, 3 Copper Bar | 3 days | 2 |
| The Net Loft | Village | 1500g | 120 Wood, 60 Fiber, 10 Clay | 3 days | 3 |
| The Museum Roof | Village | 1500g | 100 Stone, 5 Copper Bar, 2 Quartz | 2 days | 3 |
| The Chandlery | Village | 3000g | 150 Wood, 5 Iron Bar, 1 Cloth | 3 days | 4 |
| Gable House | Village | 4000g | 150 Wood, 120 Stone, 3 Iron Bar, 3 Quartz | 4 days | 5 |
| A Bakery of Their Own | Village | 8000g | 150 Stone, 20 Clay, 15 Hardwood, 5 Flour | 5 days | 6 |
| The Bandstand | Village | 10000g | 30 Hardwood, 2 Gold Bar, 2 Cloth | 4 days | 7 |

Once they stand, Bram makes them bigger:

| Building and level | Gold | Materials | Takes |
|---|---|---|---|
| Coop 2 | 9000g | 300 Wood, 120 Stone | 2 days |
| Coop 3 | 18000g | 30 Hardwood, 200 Stone | 2 days |
| Barn 2 | 12000g | 350 Wood, 150 Stone | 2 days |
| Barn 3 | 24000g | 40 Hardwood, 250 Stone | 2 days |
| Farmhouse 3 | 30000g | 60 Hardwood, 200 Stone | 3 days |

