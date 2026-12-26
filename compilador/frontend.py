"""Sintaxis de sistemas: extiende el lexer y parser educativos sin modificarlos."""
from dataclasses import dataclass

from dragonscript import ast_nodes as ast
from dragonscript.errors import ParserError
from dragonscript.lexer import Lexer
from dragonscript.parser import Parser
from dragonscript.tokens import TokenType as T


@dataclass
class Prohibido(ast.Node):
    body: ast.Block
    line: int = 0


@dataclass
class Clon(ast.Node):
    call: ast.Node
    line: int = 0


@dataclass
class Poseer(ast.Node):
    name: str
    body: ast.Block
    line: int = 0


class LexerSistema(Lexer):
    def _number(self, first, start_col):
        if first == "0" and self._peek() in "xX":
            self._advance()
            digits = ""
            while self._peek() in "0123456789abcdefABCDEF":
                digits += self._advance()
            if not digits:
                raise ParserError("Número hexadecimal vacío", self.line)
            self._add(T.NUMBER, "0x" + digits, value=int(digits, 16), col=start_col)
        else:
            super()._number(first, start_col)


class ParserSistema(Parser):
    def _type(self):
        name = self._expect(T.IDENTIFIER, "Se esperaba un tipo").lexeme
        if self._match(T.LBRACKET):
            size = self._expect(T.NUMBER, "Se esperaba el tamaño de la lista").value
            self._expect(T.RBRACKET, "Se esperaba ']'")
            return (name, size)
        return name

    def _statement(self):
        tok = self._current()
        if tok.type == T.IDENTIFIER and tok.lexeme == "PROHIBIDO":
            self._advance()
            return Prohibido(self._block(), tok.line)
        if tok.type == T.IDENTIFIER and tok.lexeme == "CLON" and self._peek(1).type == T.IDENTIFIER:
            self._advance()
            call = self._expression()
            self._end_statement()
            return Clon(call, tok.line)
        if tok.type == T.IDENTIFIER and self._peek(1).type == T.IDENTIFIER:
            if tok.lexeme == "ESFERA":
                node = self._ki_declaration()
                node.shared = True
                return node
            if tok.lexeme == "POSEER":
                self._advance()
                name = self._advance().lexeme
                return Poseer(name, self._block(), tok.line)
        return super()._statement()

    def _ki_declaration(self):
        line = self._advance().line
        name = self._expect(T.IDENTIFIER, "Se esperaba un nombre").lexeme
        kind = self._type() if self._match(T.COLON) else None
        value = self._expression() if self._match(T.ASSIGN) else None
        self._end_statement()
        node = ast.KIDeclaration(name, value, line)
        node.kind = kind
        return node

    def _params(self):
        self._expect(T.LPAREN, "Se esperaba '('")
        params = []
        while not self._check(T.RPAREN):
            name = self._expect(T.IDENTIFIER, "Se esperaba un parámetro").lexeme
            self._expect(T.COLON, f"Falta el tipo de '{name}' (ej: {name}: entero)")
            params.append((name, self._type()))
            if not self._match(T.COMMA):
                break
        self._expect(T.RPAREN, "Se esperaba ')'")
        return params

    def _function(self, procedure):
        line = self._advance().line
        name = self._expect(T.IDENTIFIER, "Se esperaba un nombre").lexeme
        params = self._params()
        returns = self._type() if not procedure and self._match(T.COLON) else None
        node = ast.TechniqueDeclaration(name, params, self._block(),
                                        is_procedure=procedure, line=line)
        node.returns = returns
        return node

    def _technique_declaration(self):
        return self._function(False)

    def _roshi_declaration(self):
        return self._function(True)

    def _warrior_declaration(self):
        line = self._advance().line
        name = self._expect(T.IDENTIFIER, "Se esperaba un nombre").lexeme
        if self._check(T.EVOLVES):
            raise ParserError("El compilador todavía no admite EVOLUCIONA", line)
        self._skip_newlines()
        self._expect(T.LBRACE, "Se esperaba '{'")
        self._skip_newlines()
        fields, methods = [], []
        while not self._check(T.RBRACE) and not self._check(T.EOF):
            if self._check(T.TECHNIQUE):
                methods.append(self._function(False))
            else:
                field = self._expect(T.IDENTIFIER, "Se esperaba un campo").lexeme
                self._expect(T.COLON, "Los campos se declaran como nombre: tipo")
                fields.append((field, self._type()))
            self._skip_newlines()
        self._expect(T.RBRACE, "Se esperaba '}'")
        node = ast.WarriorDeclaration(name, [], methods, fields, line)
        return node


def analizar(source):
    return ParserSistema(LexerSistema(source).tokenize()).parse()
