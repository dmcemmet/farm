//! Names to roll for yourself and your farm.
use sim::lang::{self, Lang};

const WOMEN: &str = "Ada Adela Agatha Agnes Alba Alice Alma Althea Amabel Amelia Anneke Anouk Anthea Astrid Aurelia Ava Beatrix Bella \
    Bernadette Bertha Betsy Bridget Brigid Camille Carmen Cecily Celeste Celia Clara Clementine Cora Cordelia Dahlia Daphne Daria \
    Delia Delphine Dinah Dora Dorothea Edith Effie Eileen Elena Eliza Eloise Elsa Elsie Emmeline Enid Erin Esme Esther Etta \
    Eudora Eva Evelyn Fatima Faye Felicity Fenella Fiona Flora Florence Freya Frida Gemma Georgia Gilda Ginger Greta Gwen Hana \
    Hattie Hazel Heidi Helen Henrietta Hester Hilda Honor Ida Imogen Ingrid Iona Irene Iris Isla Ivy Jane Jemima Josephine Joyce \
    Judith June Katya Keziah Kirsten Lara Laurel Leila Lena Leonora Lettice Lila Lily Linnea Lois Lorna Lottie Louisa Lucia \
    Lucy Lydia Mabel Maeve Magnolia Maisie Margot Maria Marigold Martha Matilda Maud Mavis May Meera Mei Mercy Mildred Millie \
    Minnie Miriam Moira Molly Myrtle Nadia Naomi Nell Nettie Niamh Nina Nora Octavia Olive Opal Ottilie Pansy Pearl Penelope \
    Petra Philippa Phoebe Pippa Polly Poppy Primrose Priya Prudence Ramona Rhoda Rosa Rosalind Rose Rosie Ruby Ruth Sabine \
    Saoirse Selma Signe Silvia Siobhan Sofia Solveig Stella Susanna Sybil Tabitha Tess Thea Theodora Tilda Tilly Una Ursula \
    Valerie Vera Verity Viola Violet Wilhelmina Winifred Xanthe Yara Yasmin Yvette Zadie Zara Zelda Zora";
const MEN: &str = "Abel Abner Adrian Ajax Alaric Albert Albie Alfie Alistair Amos Anders Angus Anton Archie Arlo Arne Arthur \
    Asa Atticus August Aziz Barney Bartholomew Basil Benedict Benjamin Bernard Bert Bjorn Boris Bruno Byron Caleb Callum Carlos \
    Casper Cedric Chester Clarence Claude Clement Clifford Clive Colin Conrad Cormac Cornelius Cosmo Cuthbert Cyril Damian Dexter \
    Diego Digby Dominic Donald Dougal Duncan Earl Eamon Edgar Edmund Edwin Eli Elias Elmer Emil Emmett Enzo Ernest Eustace Evander \
    Ezra Felix Ferdinand Fergus Finn Fletcher Floyd Francis Franz Fred Gabriel Gareth George Gerald Gideon Gilbert Giles Godfrey \
    Gordon Graham Gregor Grover Gus Gustav Hamish Hank Hans Harold Harris Harvey Hector Henry Herbert Herman Hiroshi Homer Horace \
    Howard Hubert Hugh Hugo Humphrey Ian Idris Ignatius Igor Isaac Ivan Ivor Jack Jacob Jago Jarvis Jasper Jem Jerome Joel Jonah \
    Joseph Julian Kasper Kenji Kit Klaus Lachlan Lars Laurence Leif Leo Leon Leopold Lewis Linus Lionel Lorenzo Louis Lucas Ludwig \
    Luther Magnus Malcolm Manfred Marcel Marius Martin Mateo Maurice Max Maxwell Merlin Milo Monty Mortimer Murray Nathaniel Ned \
    Neville Noah Norman Olaf Oliver Omar Orson Oscar Oswald Otis Otto Owen Pablo Pascal Patrick Percy Peter Philip Piers Quentin \
    Rafferty Ralph Raymond Reginald Reuben Rohan Roland Roman Rory Rufus Rupert Samir Samuel Saul Sebastian Seamus Silas Simon \
    Solomon Stanley Stefan Stellan Sven Tariq Ted Thaddeus Theo Thomas Tobias Truman Tully Ulric Vernon Victor Vincent Virgil \
    Walter Warren Wilbur Wilfred William Winston Wolfgang Yusuf Zachary";
const EITHER: &str =
    "Alder Alex Andy Arden Ari Ash Aspen Avery Bay Billie Blair Blue Bo Briar Brook Casey Cass Charlie Clover Corin \
    Dale Dana Darcy Devon Drew Echo Ellis Ember Fable Fern Finch Frankie Gale Grey Hollis Jamie Jay Jess Jules Juno Kai \
    Kerry Kim Kira Lake Lark Lee Lou Lux Marlow Max Merle Morgan Moss Nico Oakley Pat Perry Phoenix Quill Quinn Rafi Reed Reese \
    Remy Ren River Robin Rowan Rue Rye Sage Sam Sandy Sasha Shay Skye Sol Sorrel Sparrow Sunny Tam Teal Terry Thistle Toni Val \
    Vesper Wren Wynn Yarrow Yuri Zephyr";
const POLKI: &str = "Agnieszka Aleksandra Alicja Aniela Anna Antonina Apolonia Barbara Basia Beata Bogna Bożena Bronisława Celina \
    Danuta Dobrawa Dorota Elżbieta Emilia Ewa Felicja Franciszka Gabriela Genowefa Grażyna Halina Hania Helena Honorata Irena \
    Iza Jadwiga Jagna Jagoda Janina Joanna Jolanta Julia Justyna Kalina Karolina Kasia Kinga Klara Krystyna Łucja Lena Liliana \
    Magda Maja Malina Małgorzata Marianna Maryla Marzena Michalina Milena Mira Monika Nadzieja Natalia Oliwia Oliwka Otylia Pola \
    Renata Rozalia Róża Sabina Stanisława Stefania Sylwia Tekla Teresa Urszula Wanda Weronika Wiesława Wiktoria Zofia Zosia Zuzanna";
const POLACY: &str =
    "Adam Aleksander Andrzej Antek Antoni Artur Bartek Błażej Bogdan Bogusław Bolek Bronek Cezary Czesław Damian \
    Daniel Darek Dawid Dominik Edward Emil Eryk Eugeniusz Feliks Filip Franek Franciszek Fryderyk Grzegorz Gustaw Henryk Hubert \
    Ignacy Igor Jacek Jakub Jan Janek Janusz Jarosław Jerzy Józef Julek Juliusz Kacper Kajetan Karol Kazimierz Konrad Krzysztof \
    Lech Leszek Łukasz Maciej Marcin Marek Mateusz Michał Mieszko Mikołaj Miłosz Olek Oskar Paweł Piotr Przemek Radek Rafał \
    Remigiusz Roman Ryszard Sławomir Stach Stanisław Staszek Szymon Tadeusz Tomasz Tymon Wacław Wiesław Wiktor Witold Władysław \
    Wojtek Zbigniew Zdzisław Zenon Zygmunt";
const FARMS: &str = "Acorn Appledown Ashcombe Barleymow Beechcroft Birchgrove Blackthorn Bluebell Bramble Brackenhill Briarwood \
    Brookside Buttercup Candlewick Catkin Chaffinch Cherrytree Cloverfield Cobnut Coppice Cornflower Cowslip Crabapple Crowfoot \
    Curlew Daisyfield Dewpond Dovecote Dunmere Eastfold Elderflower Elmstead Fallow Fernhill Fieldfare Firefly Foxglove Furrow \
    Gorse Goosegreen Greengage Harebell Harrow Hawthorn Haymaker Hazelmere Heathfold Hedgerow Highfield Hillside Hollow Honeycomb \
    Honeysuckle Hopfield Hornbeam Humblebee Juniper Kestrel Kingcup Lambsfold Larkrise Lavender Longacre Lowmeadow Mapledown \
    Marigold Meadowsweet Merrow Millbrook Millstone Mistletoe Moonrise Moorhen Mossgate Mulberry Nettlebed Nightjar Nutmeadow \
    Oakhurst Oldbarn Orchard Otterbrook Oxbow Peapod Pebblebrook Plumtree Pondside Puddleduck Quince Quickset Rainbarrel Redfold \
    Rosehip Rushmere Saltmeadow Skylark Sloe Snowdrop Sorrel Southacre Speedwell Starling Stonecrop Strawbale Sunnyside Sweetbriar \
    Swallowtail Sycamore Thistledown Thornbury Thrushcross Thyme Turnpike Twelveacre Vetch Violet Wagtail Watermeadow Westering \
    Wheatear Whistledown Wickfield Wildgarlic Willowmere Windfall Windmill Woodruff Woodsmoke Wrensnest Yarrow Yewtree";
const FARMY: &str =
    "Bielik Borówka Brzozówka Bociany Chabry Czereśnia Dębina Dolina Dzięcioł Grusza Jabłonka Jagódka Jarzębina Jaskółka \
    Jesiony Kalina Kasztany Koniczyna Leszczyna Lipki Łąki Maciejka Makowo Malinówka Miodowo Modrzew Nasturcja Ostoja Olszyna \
    Paprocie Pasieka Pigwa Polana Poziomka Rumianek Rzepak Sady Skowronek Słonecznik Sosnówka Stokrotka Świerki Topola Wierzbina \
    Wiśniówka Wrzosy Zacisze Zagroda Żabieniec Żurawie Żytnia";

/// What there is to choose from: `i` is 0 for people, 1 for farms.
pub fn pool(i: usize, she: Option<bool>) -> Vec<&'static str> {
    let polish = lang::now() == Lang::Polish;
    let mut v: Vec<&str> = vec![];
    let mut add = |s: &'static str| v.extend(s.split_whitespace());
    if i == 1 {
        add(if polish { FARMY } else { FARMS })
    } else {
        if she != Some(false) {
            add(if polish { POLKI } else { WOMEN })
        }
        if she != Some(true) {
            add(if polish { POLACY } else { MEN })
        }
        if !polish {
            add(EITHER)
        }
        // the village has its own people already
        v.retain(|n| !sim::DATA.npcs.iter().any(|p| p.name.split(' ').next() == Some(n)))
    }
    v.sort_unstable();
    v.dedup();
    v
}

/// Whether a word came out of the lists, as against out of the player's head.
pub fn ours(i: usize, s: &str) -> bool {
    pool(i, None).contains(&s)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_name_fits_its_box_and_can_be_drawn() {
        for l in [Lang::Polish, Lang::English] {
            lang::set(l, false);
            for (i, she, least) in [(0, Some(true), 75), (0, Some(false), 75), (0, None, 150), (1, None, 48)] {
                let v = pool(i, she);
                assert!(v.len() >= least, "{l:?} {i} {she:?}: {}", v.len());
                for n in v {
                    assert!(n.chars().count() <= 12, "{n}");
                    assert!(n.chars().all(|c| art::font::GLYPHS.contains_key(&c)), "{n}")
                }
            }
        }
    }
}
