CREATE TABLE `companies` (
  `id` binary(16) NOT NULL,
  `singleton_key` tinyint NOT NULL DEFAULT '1',
  `legal_name` varchar(200) NOT NULL,
  `trade_name` varchar(200) DEFAULT NULL,
  `tax_id` varchar(50) DEFAULT NULL,
  `email` varchar(254) DEFAULT NULL,
  `phone` varchar(40) DEFAULT NULL,
  `website` varchar(255) DEFAULT NULL,
  `street` varchar(255) DEFAULT NULL,
  `city` varchar(100) DEFAULT NULL,
  `region` varchar(100) DEFAULT NULL,
  `country` varchar(100) DEFAULT NULL,
  `postal_code` varchar(30) DEFAULT NULL,
  `logo_path` varchar(500) DEFAULT NULL,
  `pdf_logo_path` varchar(500) DEFAULT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `singleton_key` (`singleton_key`),
  CONSTRAINT `chk_companies_installation_id` CHECK ((`id` = 0x92000000000000000000000000000001)),
  CONSTRAINT `chk_companies_singleton` CHECK ((`singleton_key` = 1))
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE `company_unit_settings` (
  `id` binary(16) NOT NULL,
  `company_id` binary(16) NOT NULL,
  `preset` varchar(30) NOT NULL,
  `unit_code` varchar(20) NOT NULL,
  `enabled` tinyint(1) NOT NULL DEFAULT '1',
  `sort_order` int NOT NULL DEFAULT '0',
  PRIMARY KEY (`id`),
  UNIQUE KEY `uk_company_unit` (`company_id`,`unit_code`),
  KEY `idx_company_unit_company` (`company_id`),
  CONSTRAINT `fk_company_unit_company` FOREIGN KEY (`company_id`) REFERENCES `companies` (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE `company_settings` (
  `company_id` binary(16) NOT NULL,
  `units_enabled` tinyint(1) NOT NULL DEFAULT '1',
  `sell_by_lot_enabled` tinyint(1) NOT NULL DEFAULT '1',
  `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
  PRIMARY KEY (`company_id`),
  CONSTRAINT `fk_company_settings_company` FOREIGN KEY (`company_id`) REFERENCES `companies` (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;
