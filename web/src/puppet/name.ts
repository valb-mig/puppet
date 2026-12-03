import { hash } from './seed'

const names = [
  'Vita', 'Cloe', 'Malu', 'Nina', 'Theo', 'Iris', 'Bia', 'Duda', 'Nico', 'Tito', 'Lila', 'Lulu', 'Mimi', 'Juju',
  'Kiko', 'Bento', 'Caio', 'Davi', 'Gael', 'Ivo', 'Joca', 'Leo', 'Luca', 'Lino', 'Mila', 'Nara', 'Noa', 'Pipa',
  'Pipo', 'Rafa', 'Remi', 'Rita', 'Sami', 'Sara', 'Tati', 'Teca', 'Tobi', 'Vini', 'Yuri', 'Zeca', 'Zoe', 'Zuza',
  'Cacau', 'Dora', 'Edu', 'Fifi', 'Gabi', 'Guto', 'Bubi', 'Jade', 'Juca', 'Kika', 'Lola', 'Mabel', 'Nilo', 'Nuno',
  'Otto', 'Paco', 'Pepe', 'Rubi', 'Sofi', 'Yago', 'Zara', 'Yoshi', 'Momo', 'Nemo', 'Lumi', 'Nami', 'Taro', 'Hana',
  'Koda', 'Suki', 'Miko', 'Riko', 'Tofu', 'Pingo', 'Bingo', 'Dengo', 'Pudim', 'Mochi', 'Caju', 'Kiwi', 'Figo',
  'Lupi', 'Dudu', 'Neno', 'Tuca', 'Babi', 'Didi', 'Gigi', 'Lelo', 'Mano', 'Nana', 'Vivi', 'Nino', 'Tilo', 'Vavá',
  'Zico', 'Lori', 'Bolo', 'Biju', 'Chico', 'Dino', 'Faro', 'Kuma', 'Lalo', 'Mira', 'Tina', 'Ozzy', 'Pita', 'Tuti',
]

export const nameOf = (seed: string) => names[hash(`${seed}:nome`) % names.length]
