UPDATE `products` SET `base_unit` = 'M'
WHERE `code` LIKE 'NYLON%' AND `base_unit` <> 'M';

UPDATE `products` SET `base_unit` = 'KG'
WHERE `code` LIKE 'MONET%' AND `base_unit` <> 'KG';

UPDATE `products` SET `base_unit` = 'KG'
WHERE (
    `code` LIKE 'ANCLA%'
    OR `code` LIKE 'ESTOPA%'
    OR `code` = 'EST-001'
    OR `code` = 'CLAVO008'
) AND `base_unit` <> 'KG';
