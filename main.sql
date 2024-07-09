/*
 Navicat Premium Data Transfer

 Source Server         : myApp
 Source Server Type    : SQLite
 Source Server Version : 3035005 (3.35.5)
 Source Schema         : main

 Target Server Type    : SQLite
 Target Server Version : 3035005 (3.35.5)
 File Encoding         : 65001

 Date: 08/07/2024 22:39:51
*/

PRAGMA foreign_keys = false;

-- ----------------------------
-- Table structure for dish
-- ----------------------------
DROP TABLE IF EXISTS "dish";
CREATE TABLE "dish" (
  "dish_id" INTEGER PRIMARY KEY AUTOINCREMENT,
  "dish_name" TEXT,
  "dish_price" INTEGER,
  "dish_type_id" INTEGER,
  "shop_id" INTEGER,
  "create_time" TEXT,
  "org_id" INTEGER,
  "dish_picture" TEXT
);

-- ----------------------------
-- Records of dish
-- ----------------------------
INSERT INTO "dish" VALUES (1, NULL, NULL, NULL, 2, '2024-07-07 13:10:07', 0, 'http://www.baidu.com');
INSERT INTO "dish" VALUES (2, '土豆丝', 3500, NULL, NULL, '2024-07-08 09:24:15', 0, 'sdfasdfsadfsadfsddfs');

-- ----------------------------
-- Table structure for dish_type
-- ----------------------------
DROP TABLE IF EXISTS "dish_type";
CREATE TABLE "dish_type" (
  "dish_type_id" INTEGER PRIMARY KEY AUTOINCREMENT,
  "dish_type_name" TEXT,
  "create_time" TEXT,
  "org_id" INTEGER
);

-- ----------------------------
-- Records of dish_type
-- ----------------------------
INSERT INTO "dish_type" VALUES (1, '淮南菜', NULL, 0);

-- ----------------------------
-- Table structure for shop
-- ----------------------------
DROP TABLE IF EXISTS "shop";
CREATE TABLE "shop" (
  "shop_id" INTEGER NOT NULL,
  "shop_name" TEXT,
  "shop_location" TEXT,
  "shop_picture" TEXT,
  "shop_business_time" text,
  "shop_contact" TEXT,
  "create_time" DATE,
  "org_id" INTEGER,
  PRIMARY KEY ("shop_id")
);

-- ----------------------------
-- Records of shop
-- ----------------------------
INSERT INTO "shop" VALUES (1, '中关村店', NULL, NULL, NULL, NULL, NULL, 0);

-- ----------------------------
-- Table structure for sqlite_sequence
-- ----------------------------
DROP TABLE IF EXISTS "sqlite_sequence";
CREATE TABLE "sqlite_sequence" (
  "name",
  "seq"
);

-- ----------------------------
-- Records of sqlite_sequence
-- ----------------------------
INSERT INTO "sqlite_sequence" VALUES ('sys_user_role', 497);
INSERT INTO "sqlite_sequence" VALUES ('sys_user', 1001172);
INSERT INTO "sqlite_sequence" VALUES ('sys_menu', 15);
INSERT INTO "sqlite_sequence" VALUES ('sys_role_menu', 17);
INSERT INTO "sqlite_sequence" VALUES ('sys_org', 15);
INSERT INTO "sqlite_sequence" VALUES ('dish', 2);
INSERT INTO "sqlite_sequence" VALUES ('dish_type', 1);

-- ----------------------------
-- Table structure for sys_menu
-- ----------------------------
DROP TABLE IF EXISTS "sys_menu";
CREATE TABLE "sys_menu" (
  "menu_id" INTEGER PRIMARY KEY AUTOINCREMENT,
  "menu_name" TEXT,
  "permission" TEXT,
  "path" TEXT,
  "create_time" TEXT,
  "parent_id" INTEGER,
  "url" TEXT,
  "type" INTEGER
);

-- ----------------------------
-- Records of sys_menu
-- ----------------------------
INSERT INTO "sys_menu" VALUES (1, '用户管理', NULL, '/user', '2022-00-01 12:00:00', 0, '/user', 1);
INSERT INTO "sys_menu" VALUES (2, '添加用户', NULL, '/user/add_user', '2022-00-01 12:00:00', 1, '/user/add_user', 3);
INSERT INTO "sys_menu" VALUES (3, '删除用户', NULL, '/user/del_user', '2022-00-01 12:00:00', 1, '/user/del_user', 3);
INSERT INTO "sys_menu" VALUES (4, '角色管理', NULL, '/role', '2022-00-01 12:00:00', 0, '/role', 1);
INSERT INTO "sys_menu" VALUES (5, '添加角色', NULL, '/role/add_role', '2022-00-01 12:00:00', 4, '/role/add_role', 3);
INSERT INTO "sys_menu" VALUES (6, '删除角色', NULL, '/role/del_role', '2022-00-01 12:00:00', 4, '/role/del_role', 3);
INSERT INTO "sys_menu" VALUES (10, '用户列表', NULL, '/user/page_user', '2022-00-01 12:00:00', 1, '/user/page_user', 2);
INSERT INTO "sys_menu" VALUES (11, '角色列表', NULL, '/role/page_role', '2022-00-01 12:00:00', 4, '/role/page_role', 2);
INSERT INTO "sys_menu" VALUES (12, '菜品管理', NULL, '/dish', '2022-00-01 12:00:00', 0, '/dish', 1);
INSERT INTO "sys_menu" VALUES (13, '添加菜品', NULL, '/dish/add', '2022-00-01 12:00:00', 12, '/dish/add', 3);
INSERT INTO "sys_menu" VALUES (14, '编辑菜品', NULL, '/dish/edit', '2022-00-01 12:00:00', 12, '/dish/edit', 3);
INSERT INTO "sys_menu" VALUES (15, '菜品列表', NULL, '/dish/query_page', '2022-00-01 12:00:00', 12, '/dish/query_page', 2);

-- ----------------------------
-- Table structure for sys_org
-- ----------------------------
DROP TABLE IF EXISTS "sys_org";
CREATE TABLE "sys_org" (
  "org_id" INTEGER PRIMARY KEY AUTOINCREMENT,
  "org_name" TEXT,
  "create_time" TEXT,
  "remark" TEXT
);

-- ----------------------------
-- Records of sys_org
-- ----------------------------
INSERT INTO "sys_org" VALUES (0, '平台', '1', '1');
INSERT INTO "sys_org" VALUES (2, '测试2', '1', '1');
INSERT INTO "sys_org" VALUES (3, '测试3', '1', '1');
INSERT INTO "sys_org" VALUES (4, '测试1', '1', '1');
INSERT INTO "sys_org" VALUES (5, '测试1', '1', '1');
INSERT INTO "sys_org" VALUES (6, '测试1', '1', '1');
INSERT INTO "sys_org" VALUES (7, '测试1', '1', '1');
INSERT INTO "sys_org" VALUES (8, '测试1', '1', '1');
INSERT INTO "sys_org" VALUES (9, '测试1', '1', '1');
INSERT INTO "sys_org" VALUES (10, '测试3', '1', '1');
INSERT INTO "sys_org" VALUES (11, '测试3', '1', '1');
INSERT INTO "sys_org" VALUES (12, '测试1', '1', '1');
INSERT INTO "sys_org" VALUES (13, '测试1', '1', '1');
INSERT INTO "sys_org" VALUES (14, '测试1', '1', '1');
INSERT INTO "sys_org" VALUES (15, '测试1', '1', '1');

-- ----------------------------
-- Table structure for sys_role
-- ----------------------------
DROP TABLE IF EXISTS "sys_role";
CREATE TABLE "sys_role" (
  "role_id" INTEGER NOT NULL,
  "role_name" TEXT,
  "parent_id" INTEGER,
  "create_time" text,
  "state" integer,
  "org_id" INTEGER,
  PRIMARY KEY ("role_id")
);

-- ----------------------------
-- Records of sys_role
-- ----------------------------
INSERT INTO "sys_role" VALUES (1, '系统超级管理员', 0, '2024-02-02 00:00:00', 1, 0);
INSERT INTO "sys_role" VALUES (2, 'A机构管理员', 1, NULL, 1, 2);
INSERT INTO "sys_role" VALUES (3, 'B机构管理员', 1, NULL, 1, 3);
INSERT INTO "sys_role" VALUES (4, 'A机构业务员1组长', 2, NULL, 1, 2);
INSERT INTO "sys_role" VALUES (5, 'A机构业务员', 2, NULL, 1, 2);
INSERT INTO "sys_role" VALUES (6, 'B机构业务员1组长', 3, NULL, 1, 3);
INSERT INTO "sys_role" VALUES (7, 'B机构业务员', 6, NULL, 1, 3);

-- ----------------------------
-- Table structure for sys_role_menu
-- ----------------------------
DROP TABLE IF EXISTS "sys_role_menu";
CREATE TABLE "sys_role_menu" (
  "role_menu_id" INTEGER PRIMARY KEY AUTOINCREMENT,
  "role_id" INTEGER,
  "menu_id" INTEGER,
  "org_id" INTEGER,
  "create_time" TEXT
);

-- ----------------------------
-- Records of sys_role_menu
-- ----------------------------
INSERT INTO "sys_role_menu" VALUES (1, 1, 1, 0, '2022-01-01 10:20:30');
INSERT INTO "sys_role_menu" VALUES (6, 1, 2, 0, '2022-01-01 10:20:30');
INSERT INTO "sys_role_menu" VALUES (7, 1, 3, 0, '2022-01-01 10:20:30');
INSERT INTO "sys_role_menu" VALUES (8, 1, 4, 0, '2022-01-01 10:20:30');
INSERT INTO "sys_role_menu" VALUES (9, 1, 5, 0, '2022-01-01 10:20:30');
INSERT INTO "sys_role_menu" VALUES (10, 1, 6, 0, '2022-01-01 10:20:30');
INSERT INTO "sys_role_menu" VALUES (11, 1, 10, 0, '2022-01-01 10:20:30');
INSERT INTO "sys_role_menu" VALUES (12, 1, 11, 0, '2022-01-01 10:20:30');
INSERT INTO "sys_role_menu" VALUES (13, 1, 12, 0, '2022-01-01 10:20:30');
INSERT INTO "sys_role_menu" VALUES (14, 1, 13, 0, '2022-01-01 10:20:30');
INSERT INTO "sys_role_menu" VALUES (15, 1, 14, 0, '2022-01-01 10:20:30');
INSERT INTO "sys_role_menu" VALUES (16, 1, 15, 0, '2022-01-01 10:20:30');

-- ----------------------------
-- Table structure for sys_token
-- ----------------------------
DROP TABLE IF EXISTS "sys_token";
CREATE TABLE "sys_token" (
  "token_id" INTEGER PRIMARY KEY AUTOINCREMENT,
  "token_key" TEXT,
  "create_time" TEXT,
  "token_value" TEXT
);

-- ----------------------------
-- Records of sys_token
-- ----------------------------

-- ----------------------------
-- Table structure for sys_user
-- ----------------------------
DROP TABLE IF EXISTS "sys_user";
CREATE TABLE "sys_user" (
  "user_id" INTEGER PRIMARY KEY AUTOINCREMENT,
  "user_name" TEXT,
  "password" TEXT,
  "real_name" TEXT,
  "phone" TEXT,
  "admin" INTEGER,
  "remark" TEXT,
  "create_time" TEXT,
  "org_id" INTEGER,
  "state" integer,
  "name" TEXT
);

-- ----------------------------
-- Records of sys_user
-- ----------------------------
INSERT INTO "sys_user" VALUES (1001162, 'admin', 'admin', 'admin', '18888888888', 0, '18888888888', '2024-06-09 15:43:37', 0, 1, 'admin');
INSERT INTO "sys_user" VALUES (1001163, 'admin1', 'admin', 'admin', '18888888888', 1, '18888888888', '2024-06-09 15:43:37', 1, 1, 'admin');
INSERT INTO "sys_user" VALUES (1001164, 'admin2', 'admin', 'admin', '18888888888', 1, '18888888888', '2024-06-09 15:43:37', 1, 1, 'admin');
INSERT INTO "sys_user" VALUES (1001165, 'ad', 'admin', 'admin', '18888888888', 1, '18888888888', '2024-06-09 15:43:37', 1, 1, 'admin');
INSERT INTO "sys_user" VALUES (1001166, 'adminsadf', 'admin', 'admin', '18888888888', 1, '18888888888', '2024-06-09 15:43:37', 1, 1, 'admin');
INSERT INTO "sys_user" VALUES (1001167, 'adminserew', 'admin', 'admin', '18888888888', 1, '18888888888', '2024-06-09 15:43:37', 1, 1, 'admin');
INSERT INTO "sys_user" VALUES (1001168, 'adminfas', 'admin', 'admin', '18888888888', 1, '18888888888', '2024-06-09 15:43:37', 1, 1, 'admin');
INSERT INTO "sys_user" VALUES (1001169, 'adminsaere', 'admin', 'admin', '18888888888', 1, '18888888888', '2024-06-09 15:43:37', 1, 1, 'admin');
INSERT INTO "sys_user" VALUES (1001170, 'adminsdf', 'admin', 'admin', '18888888888', 1, '18888888888', '2024-06-09 15:43:37', 1, 1, 'admin');
INSERT INTO "sys_user" VALUES (1001171, 'adminssfwer', 'admin', 'admin', '18888888888', 1, '18888888888', '2024-06-09 15:43:37', 1, 1, 'admin');
INSERT INTO "sys_user" VALUES (1001172, 'adminssss', 'admin', 'admin', '18888888888', 1, '18888888888', '2024-06-09 15:43:37', 1, 1, 'admin');

-- ----------------------------
-- Table structure for sys_user_role
-- ----------------------------
DROP TABLE IF EXISTS "sys_user_role";
CREATE TABLE "sys_user_role" (
  "user_role_id" INTEGER PRIMARY KEY AUTOINCREMENT,
  "user_id" INTEGER,
  "role_id" INTEGER
);

-- ----------------------------
-- Records of sys_user_role
-- ----------------------------
INSERT INTO "sys_user_role" VALUES (1, 1001162, 1);

-- ----------------------------
-- Auto increment value for dish
-- ----------------------------
UPDATE "sqlite_sequence" SET seq = 2 WHERE name = 'dish';

-- ----------------------------
-- Auto increment value for dish_type
-- ----------------------------
UPDATE "sqlite_sequence" SET seq = 1 WHERE name = 'dish_type';

-- ----------------------------
-- Auto increment value for sys_menu
-- ----------------------------
UPDATE "sqlite_sequence" SET seq = 15 WHERE name = 'sys_menu';

-- ----------------------------
-- Auto increment value for sys_org
-- ----------------------------
UPDATE "sqlite_sequence" SET seq = 15 WHERE name = 'sys_org';

-- ----------------------------
-- Auto increment value for sys_role_menu
-- ----------------------------
UPDATE "sqlite_sequence" SET seq = 17 WHERE name = 'sys_role_menu';

-- ----------------------------
-- Auto increment value for sys_user
-- ----------------------------
UPDATE "sqlite_sequence" SET seq = 1001172 WHERE name = 'sys_user';

-- ----------------------------
-- Auto increment value for sys_user_role
-- ----------------------------
UPDATE "sqlite_sequence" SET seq = 497 WHERE name = 'sys_user_role';

PRAGMA foreign_keys = true;
