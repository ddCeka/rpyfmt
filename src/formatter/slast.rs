use crate::{
    ast::Screen as AstScreen,
    slast::{self, Node},
};

use super::{
    core::Formatter,
    inline::{format_argument_info, format_parameter_signature},
};

impl Formatter {
    pub(crate) fn emit_screen(&mut self, node: &AstScreen) {
        let mut line = format!("screen {}", node.screen.name);
        if let Some(parameters) = &node.screen.parameters {
            line.push_str(&format_parameter_signature(parameters));
        }
        line.push(':');

        self.line_with_trailing(&line);
        self.indented(|formatter| {
            if let Some(docstring) = &node.screen.docstring {
                formatter.line(docstring);
            }

            for (name, expr) in &node.screen.properties {
                if name == "tag" {
                    formatter.line(&format!("tag {expr}"));
                } else {
                    formatter.line(&format!("{name} {expr}"));
                }
            }

            formatter.emit_sl_nodes(&node.screen.children);
        });
    }

    fn emit_sl_nodes(&mut self, nodes: &[Node]) {
        for node in nodes {
            self.emit_sl_node(node);
        }
    }

    fn emit_sl_node(&mut self, node: &Node) {
        match node {
            Node::Displayable(displayable) => {
                self.emit_leading_comments(displayable.loc.1);
                self.emit_sl_displayable(displayable);
            }
            Node::If(if_node) => {
                self.emit_leading_comments(if_node.loc.1);
                self.emit_sl_conditional("if", &if_node.entries);
            }
            Node::ShowIf(showif_node) => {
                self.emit_leading_comments(showif_node.loc.1);
                self.emit_sl_conditional("showif", &showif_node.entries);
            }
            Node::For(for_node) => {
                self.emit_leading_comments(for_node.loc.1);
                self.emit_sl_for(for_node);
            }
            Node::Python(python) => {
                self.emit_leading_comments(python.loc.1);
                self.emit_sl_python(python);
            }
            Node::Default(default_node) => {
                self.emit_leading_comments(default_node.loc.1);
                self.line_for_source(
                    &format!("default {} = {}", default_node.name, default_node.expr),
                    default_node.loc.1,
                );
            }
            Node::Use(use_node) => {
                self.emit_leading_comments(use_node.loc.1);
                self.emit_sl_use(use_node);
            }
            Node::Transclude(node) => {
                self.emit_leading_comments(node.loc.1);
                self.line_for_source("transclude", node.loc.1);
            }
            Node::Pass(node) => {
                self.emit_leading_comments(node.loc.1);
                self.line_for_source("pass", node.loc.1);
            }
            Node::Break(node) => {
                self.emit_leading_comments(node.loc.1);
                self.line_for_source("break", node.loc.1);
            }
            Node::Continue(node) => {
                self.emit_leading_comments(node.loc.1);
                self.line_for_source("continue", node.loc.1);
            }
        }
    }

    fn emit_sl_displayable(&mut self, node: &slast::Displayable) {
        let mut line = node.name.clone();
        if !node.positional.is_empty() {
            let rendered = node
                .positional
                .iter()
                .map(|positional| {
                    if node.name == "textbutton" || node.name == "label" {
                        positional.clone()
                    } else if node.name == "text" {
                        positional.clone()
                    } else {
                        positional.clone()
                    }
                })
                .collect::<Vec<_>>();
            line.push(' ');
            line.push_str(&rendered.join(" "));
        }

        let needs_block = node.variable.is_some()
            || !node.properties.is_empty()
            || node.atl_transform.is_some()
            || node.layout_child.is_some()
            || !node.children.is_empty();

        if !needs_block {
            self.line_for_source(&line, node.loc.1);
            return;
        }

        self.line_for_source(&format!("{line}:"), node.loc.1);
        self.indented(|formatter| {
            if let Some(variable) = &node.variable {
                formatter.line(&format!("as {variable}"));
            }

            for (name, expr) in &node.properties {
                formatter.line(&format!("{name} {expr}"));
            }

            if let Some(layout_child) = &node.layout_child {
                formatter.emit_sl_has_child(layout_child);
            }

            if let Some(atl) = &node.atl_transform {
                formatter.line("at transform:");
                formatter.indented(|formatter| {
                    formatter.with_mode(super::core::Mode::AtlDirectChild, |formatter| {
                        formatter.emit_atl_block(atl)
                    });
                });
            }

            formatter.emit_sl_nodes(&node.children);
        });
    }

    fn emit_sl_has_child(&mut self, node: &Node) {
        match node {
            Node::Displayable(displayable) => {
                let mut line = format!("has {}", displayable.name);
                if !displayable.positional.is_empty() {
                    line.push(' ');
                    line.push_str(&displayable.positional.join(" "));
                }

                let has_body = displayable.variable.is_some()
                    || !displayable.properties.is_empty()
                    || displayable.atl_transform.is_some()
                    || displayable.layout_child.is_some()
                    || !displayable.children.is_empty();

                if !has_body {
                    self.line_for_source(&line, displayable.loc.1);
                    return;
                }

                self.line_for_source(&format!("{line}:"), displayable.loc.1);
                self.indented(|formatter| formatter.emit_sl_displayable_body(displayable));
            }
            _ => self.line("has pass"),
        }
    }

    fn emit_sl_displayable_body(&mut self, node: &slast::Displayable) {
        if let Some(variable) = &node.variable {
            self.line(&format!("as {variable}"));
        }
        for (name, expr) in &node.properties {
            self.line(&format!("{name} {expr}"));
        }
        if let Some(layout_child) = &node.layout_child {
            self.emit_sl_has_child(layout_child);
        }
        if let Some(atl) = &node.atl_transform {
            self.line("at transform:");
            self.indented(|formatter| {
                formatter.with_mode(super::core::Mode::AtlDirectChild, |formatter| {
                    formatter.emit_atl_block(atl)
                });
            });
        }
        self.emit_sl_nodes(&node.children);
    }

    fn emit_sl_conditional(
        &mut self,
        first_keyword: &str,
        entries: &[(Option<String>, slast::Block)],
    ) {
        for (index, (condition, block)) in entries.iter().enumerate() {
            let header = if index == 0 {
                format!(
                    "{first_keyword} {}:",
                    condition
                        .as_deref()
                        .expect("screen conditionals should have a first condition")
                )
            } else if let Some(condition) = condition {
                format!("elif {condition}:")
            } else {
                "else:".to_string()
            };

            self.line(&header);
            self.indented(|formatter| formatter.emit_sl_block(block));
        }
    }

    fn emit_sl_for(&mut self, node: &slast::For) {
        let mut line = format!("for {}", node.target);
        if let Some(index_expression) = &node.index_expression {
            line.push_str(&format!(" index {index_expression}"));
        }
        line.push_str(&format!(" in {}:", node.iterable));
        self.line_for_source(&line, node.loc.1);
        self.indented(|formatter| formatter.emit_sl_block(&node.block));
    }

    fn emit_sl_block(&mut self, block: &slast::Block) {
        for (name, expr) in &block.properties {
            self.line(&format!("{name} {expr}"));
        }
        self.emit_sl_nodes(&block.children);
    }

    fn emit_sl_python(&mut self, node: &slast::Python) {
        if node.block {
            let formatted = self.format_python_block_source(&node.source, node.loc.1);
            self.line_for_source("python:", node.loc.1);
            self.indented(|formatter| {
                for line in formatted.lines() {
                    formatter.line(line);
                }
            });
        } else {
            self.line_for_source(&format!("$ {}", node.source), node.loc.1);
        }
    }

    fn emit_sl_use(&mut self, node: &slast::Use) {
        let mut line = String::from("use ");
        match &node.target {
            slast::UseTarget::Name(name) => line.push_str(name),
            slast::UseTarget::Expression(expr) => {
                line.push_str(&format!("expression {expr}"));
                if node.pass_context {
                    line.push_str(" pass");
                }
            }
        }
        if let Some(arguments) = &node.arguments {
            line.push_str(&format_argument_info(arguments));
        }
        if let Some(id_expr) = &node.id_expr {
            line.push_str(&format!(" id {id_expr}"));
        }
        if let Some(variable) = &node.variable {
            line.push_str(&format!(" as {variable}"));
        }

        if let Some(block) = &node.block {
            self.line_for_source(&format!("{line}:"), node.loc.1);
            self.indented(|formatter| formatter.emit_sl_block(block));
        } else {
            self.line_for_source(&line, node.loc.1);
        }
    }
}
