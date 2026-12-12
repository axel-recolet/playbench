// Contournement d'un prérequis : on ne doit jamais passer la porte nord sans la clé.
// Départ après la clé (non ramassée), puis exploration aléatoire sous l'invariant.
// Avec `games/dungeon-keys/bugs/porte_sautable.patch` (porte de 120 px), l'exploration
// trouve seule le saut par-dessus la porte.
spawn_player("room2/key_side");
let door_x = entity("door_north").pos().x;
invariant("pas de porte sans clé", || player().pos().x < door_x || player().get("Inventory").contains("key_red"));
for seed in 0..4 {
    let res = explore(#{ seed: seed, frames: 600, actions: #{ right: 3, jump: 2, left: 1 }, stall: 0 });
    assert(!res.found, `graine ${seed} : aucun contournement`);
    spawn_player("room2/key_side");
}
