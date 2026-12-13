# Masque de Bahtinov / Bahtinov mask pour SolidCraft

*English below.*

## Français

Un bouton **Masque / Mask** dans le ruban. Il fait un masque de Bahtinov à imprimer, d'une seule
pièce, posé à plat comme il s'imprime : la plaque des fentes sur le plateau, la collerette ou le
rebord vers le haut.

Devant l'objectif, le masque donne trois aigrettes autour d'une étoile brillante. La mise au point
est faite quand l'aigrette du milieu passe exactement entre les deux autres.

- **Instrument** : lunette, Newton ou Schmidt-Cassegrain. Pour un télescope, l'**obstruction
  centrale** (le miroir secondaire ou son support) devient un disque plein au centre. La fenêtre
  propose une taille courante, 25 % de l'ouverture pour un Newton et 35 % pour un
  Schmidt-Cassegrain : mettez celle de votre secondaire, mesurée.
- **Ouverture et focale** : le diamètre utile de l'objectif ou du miroir et la focale, en mm, sans
  réducteur ni barlow.
- **Fentes** : leur pas vaut la focale divisée par le **facteur de Bahtinov** (150 par défaut ; 150
  à 200 est courant). Fentes et barreaux font chacun la moitié du pas. Les deux quarts du bas ont
  leurs fentes inclinées de l'**angle** choisi (20° par défaut). Le plugin refuse des fentes de
  moins de 1 mm, trop fines pour l'impression, et dit quel facteur ou quelle focale convient.
- **Fixation** :
  - *Coiffe le tube* : une collerette entoure le bout du tube ou du pare-buée. Donnez son diamètre
    extérieur, mesuré au pied à coulisse.
  - *Entre dans le tube* : un rebord entre dans le tube, la plaque repose sur son bout. Donnez le
    diamètre intérieur du tube.
  - *Plaque seule* : un disque plat, avec une bordure pleine autour des fentes.
  
  Le **jeu** (0,4 mm par défaut) sépare la collerette ou le rebord du tube.
- **Impression** : l'épaisseur de la plaque (2 mm par défaut) et 0, 2 ou 3 **languettes** au bord,
  pour retirer le masque.

À la fin, la réponse du plugin donne le pas, la largeur des fentes et leur nombre dans chaque zone.

<a id="modifier-un-masque"></a>
### Modifier un masque

Le bouton **Modifier un masque / Edit a mask** : choisissez le masque ou l'une de ses faces, sa
fenêtre s'ouvre avec ses réglages, et le masque change sur place.

### Panneau du masque

Le bouton **Panneau / Panel** range à droite un panneau de cases à chiffres : ouverture, focale,
obstruction, facteur, angle, barres, tube, jeu, bord, épaisseur, languettes. Changer une case
refait sur place le dernier masque du dessin ; sans masque, la première case changée en fait un.
Des réglages refusés laissent le masque comme il était, et le panneau dit pourquoi. L'instrument
et la fixation se choisissent dans la fenêtre du masque.

La fenêtre s'ouvre dans la dernière langue employée.

## English

A **Masque / Mask** button in the ribbon. It makes a printable Bahtinov mask in one piece, lying
flat as it prints: the slotted plate on the bed, the collar or rim upwards.

In front of the objective, the mask gives three spikes round a bright star. Focus is reached when
the middle spike runs exactly between the other two.

- **Instrument**: refractor, Newtonian or Schmidt-Cassegrain. For a telescope, the **central
  obstruction** (the secondary mirror or its holder) becomes a solid disc in the centre. The window
  offers a usual size, 25 % of the aperture for a Newtonian and 35 % for a Schmidt-Cassegrain: put
  your secondary's, measured.
- **Aperture and focal length**: the clear diameter of the objective or mirror and the focal
  length, in mm, without reducer or Barlow.
- **Slots**: their pitch is the focal length divided by the **Bahtinov factor** (150 by default;
  150 to 200 is usual). Slots and bars are each half the pitch. The two lower quarters have their
  slots tilted by the chosen **angle** (20° by default). The plugin refuses slots under 1 mm, too
  thin to print, and says which factor or focal length works.
- **Mounting**:
  - *Over the tube*: a collar goes round the end of the tube or dew shield. Give its outside
    diameter, measured with calipers.
  - *Into the tube*: a rim goes into the tube, the plate rests on its end. Give the tube's inside
    diameter.
  - *Plate only*: a flat disc with a solid border round the slots.

  The **clearance** (0.4 mm by default) separates the collar or rim from the tube.
- **Printing**: the plate's thickness (2 mm by default) and 0, 2 or 3 **tabs** on the edge, to take
  the mask off.

At the end, the plugin's reply gives the pitch, the slot width and the number of slots in each
zone.

### Editing a mask

The **Modifier un masque / Edit a mask** button: pick the mask or one of its faces, its window
opens with its settings, and the mask changes in place.

### Mask panel

The **Panneau / Panel** button docks a panel of number boxes on the right: aperture, focal length,
obstruction, factor, angle, bars, tube, clearance, edge, thickness, tabs. Changing a box rebuilds
the design's latest mask in place; with no mask, the first box changed makes one. Refused
settings leave the mask as it was, and the panel says why. The instrument and the mounting are
chosen in the mask's window.

The window opens in the last language used.

## Licence

MIT (LICENSE). The shared code comes from omicore (MIT, LICENSE-omicore).
